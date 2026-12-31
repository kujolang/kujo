//! Win32 filesystem operations. This module has no UI dependencies.

use std::ffi::OsStr;
use std::mem::{align_of, size_of};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::{AsHandle, AsRawHandle, FromRawHandle};
use std::path::Path;
use std::ptr;
use std::{fs, io};

use windows_sys::Wdk::Foundation::OBJECT_ATTRIBUTES;
use windows_sys::Wdk::Storage::FileSystem::{
    FILE_CREATE, FILE_DIRECTORY_FILE, FILE_NON_DIRECTORY_FILE, FILE_OPEN, FILE_OPEN_REPARSE_POINT,
    FILE_RENAME_INFORMATION, FILE_SYNCHRONOUS_IO_NONALERT, FileFsDeviceInformation,
    FileFsFullSizeInformation, FileRenameInformation, NtCreateFile, NtQueryVolumeInformationFile,
    NtSetInformationFile,
};
use windows_sys::Wdk::System::SystemServices::{
    FILE_FS_DEVICE_INFORMATION, FILE_FS_FULL_SIZE_INFORMATION, FILE_REMOTE_DEVICE,
    FILE_REMOTE_DEVICE_VSMB, RtlValidRelativeSecurityDescriptor,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_INVALID_FUNCTION,
    ERROR_INVALID_PARAMETER, ERROR_NOT_SUPPORTED, HANDLE, INVALID_HANDLE_VALUE, LocalFree,
    NTSTATUS, OBJ_CASE_INSENSITIVE, OBJ_DONT_REPARSE, RtlNtStatusToDosError,
    STATUS_REPARSE_POINT_ENCOUNTERED, UNICODE_STRING,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, GetSecurityInfo, SE_FILE_OBJECT, SetSecurityInfo,
};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, ACL_REVISION, ACL_SIZE_INFORMATION, AclSizeInformation,
    AddAccessAllowedAceEx, CONTAINER_INHERIT_ACE, DACL_SECURITY_INFORMATION, EqualSid,
    GetAclInformation, GetLengthSid, GetSecurityDescriptorLength, GetTokenInformation,
    INHERIT_ONLY_ACE, INHERITED_ACE, InitializeAcl, IsValidSid, LABEL_SECURITY_INFORMATION,
    NO_PROPAGATE_INHERIT_ACE, OBJECT_INHERIT_ACE, OWNER_SECURITY_INFORMATION,
    PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID, TOKEN_INFORMATION_CLASS,
    TOKEN_OWNER, TOKEN_QUERY, TOKEN_USER, TokenOwner, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_ALL_ACCESS, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_READONLY,
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_ATTRIBUTE_TAG_INFO, FILE_BASIC_INFO,
    FILE_DISPOSITION_FLAG_DELETE, FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE,
    FILE_DISPOSITION_FLAG_POSIX_SEMANTICS, FILE_DISPOSITION_INFO, FILE_DISPOSITION_INFO_EX,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_READ,
    FILE_GENERIC_WRITE, FILE_ID_INFO, FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE,
    FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_TRAVERSE, FILE_WRITE_ATTRIBUTES, FileAttributeTagInfo,
    FileBasicInfo, FileDispositionInfo, FileDispositionInfoEx, FileIdInfo,
    GetFileInformationByHandleEx, READ_CONTROL, SYNCHRONIZE, SetFileInformationByHandle, WRITE_DAC,
};
use windows_sys::Win32::System::IO::{DeviceIoControl, IO_STATUS_BLOCK};
use windows_sys::Win32::System::Memory::LocalSize;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// Access for an exclusively created replacement. `DELETE` authorizes a
/// rename or discard through the file handle.
pub const REPLACEMENT_ACCESS: u32 = FILE_GENERIC_WRITE | FILE_READ_ATTRIBUTES | DELETE;

/// Keep other handles from writing or renaming the file during verification.
pub const REPLACEMENT_SHARING: u32 = FILE_SHARE_READ;

/// Access for a file staged on its way to another folder: it is read back
/// where it is copied, and `DELETE` authorizes its rename or discard
/// through the handle. Open it with [`REPLACEMENT_SHARING`].
pub const STAGED_ACCESS: u32 = FILE_GENERIC_READ | REPLACEMENT_ACCESS;

/// Access to give a finished file its name with [`publish_open_file`]
/// without writing to it: `DELETE` authorizes the rename, and reading its
/// attributes gives its identity afterwards.
pub const PUBLICATION_ACCESS: u32 = FILE_READ_ATTRIBUTES | DELETE | SYNCHRONIZE;

/// Exclude concurrent writes while allowing readers and rename.
pub const READ_WITHOUT_WRITE_SHARING: u32 = FILE_SHARE_READ | FILE_SHARE_DELETE;

/// Identity of a live filesystem object, including the full ID on ReFS.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FileIdentity {
    volume: u64,
    file: [u8; 16],
}

impl FileIdentity {
    pub fn parts(self) -> (u64, [u8; 16]) {
        (self.volume, self.file)
    }
}

/// Access required to inspect an existing input without reading its contents.
pub const INPUT_METADATA_ACCESS: u32 = FILE_READ_ATTRIBUTES;

/// Observe the filesystem change time in addition to the read-sharing guard.
pub fn file_change_time(file: &fs::File) -> io::Result<i64> {
    let mut info = FILE_BASIC_INFO::default();
    // SAFETY: The open handle is borrowed and the buffer has exactly the
    // size and alignment required for FileBasicInfo.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileBasicInfo,
            (&raw mut info).cast(),
            size_of::<FILE_BASIC_INFO>() as u32,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(info.ChangeTime)
}

/// The attributes of the open file or directory, such as
/// `FILE_ATTRIBUTE_COMPRESSED`. The handle needs `FILE_READ_ATTRIBUTES`.
pub fn file_attributes(file: &impl AsHandle) -> io::Result<u32> {
    let mut info = FILE_BASIC_INFO::default();
    // SAFETY: The open handle is borrowed and the buffer has exactly the
    // size and alignment required for FileBasicInfo.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_handle().as_raw_handle(),
            FileBasicInfo,
            (&raw mut info).cast(),
            size_of::<FILE_BASIC_INFO>() as u32,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(info.FileAttributes)
}

/// Open a disk input for attributes only, without following a final reparse
/// point. The caller can use the same API for a file or a directory.
pub fn open_input_metadata(path: &Path) -> io::Result<fs::File> {
    fs::File::options()
        .access_mode(INPUT_METADATA_ACCESS)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
}

/// Open a file or a folder by its path to rename it with
/// [`publish_open_file`] or to remove it with [`remove_open_item`], without
/// following a final reparse point. Its identity can be checked on the same
/// handle first, so the action is never on another item at that path.
pub fn open_to_move(path: &Path) -> io::Result<fs::File> {
    let open = |access| {
        fs::File::options()
            .access_mode(access)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
    };
    // On some file systems only a change of the attributes lets a read-only
    // item be removed. Not everybody who may remove an item may change them.
    open(PUBLICATION_ACCESS | FILE_WRITE_ATTRIBUTES).or_else(|error| {
        if is_one_of(&error, &[ERROR_ACCESS_DENIED]) {
            open(PUBLICATION_ACCESS)
        } else {
            Err(error)
        }
    })
}

/// Query the identity on the handle that supplies the reviewed metadata or
/// payload. Every kind of reparse point is refused.
pub fn input_file_identity(file: &fs::File) -> io::Result<FileIdentity> {
    if file.metadata()?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "reparse points cannot be ZIP inputs",
        ));
    }
    object_identity(file)
}

/// The tag of a symbolic link's reparse point (`IO_REPARSE_TAG_SYMLINK`).
const SYMLINK_REPARSE_TAG: u32 = 0xA000_000C;

/// `FSCTL_GET_REPARSE_POINT`, which reads an open reparse point's data.
const GET_REPARSE_POINT: u32 = 0x0009_00A8;

/// `MAXIMUM_REPARSE_DATA_BUFFER_SIZE`: no reparse point holds more.
const MAXIMUM_REPARSE_DATA: usize = 16 * 1024;

/// `SYMLINK_FLAG_RELATIVE`: the target is relative to the link's folder.
const SYMLINK_FLAG_RELATIVE: u32 = 1;

/// A symbolic link's target, as its reparse data records it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SymbolicTarget {
    /// The substitute name, the path the system follows: `\??\C:\x` or
    /// `\??\UNC\server\share` for an absolute link, the relative path
    /// for a relative one. The print name, only for display and free to
    /// differ, is taken only when the substitute name is empty.
    pub name: std::ffi::OsString,
    /// Whether the system reads the name from the link's folder.
    pub relative: bool,
}

/// What an item opened itself, with `FILE_FLAG_OPEN_REPARSE_POINT`, is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OpenedLink {
    /// A symbolic link, with the identity of the link itself and its
    /// target, both read from the open handle.
    Symbolic(FileIdentity, SymbolicTarget),
    /// A junction, a mount point or another reparse point that is not a
    /// symbolic link.
    OtherReparsePoint,
    /// An ordinary file or folder.
    NotReparsePoint,
}

/// Tell a symbolic link from a junction and the other reparse points, and
/// read a symbolic link's target. The handle, opened without following the
/// reparse point, needs `FILE_READ_ATTRIBUTES`.
pub fn opened_link(file: &fs::File) -> io::Result<OpenedLink> {
    let mut info = FILE_ATTRIBUTE_TAG_INFO::default();
    // SAFETY: The open handle is borrowed and the buffer has exactly the
    // size and alignment required for FileAttributeTagInfo.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_handle().as_raw_handle(),
            FileAttributeTagInfo,
            (&raw mut info).cast(),
            size_of::<FILE_ATTRIBUTE_TAG_INFO>() as u32,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(if info.FileAttributes & FILE_ATTRIBUTE_REPARSE_POINT == 0 {
        OpenedLink::NotReparsePoint
    } else if info.ReparseTag == SYMLINK_REPARSE_TAG {
        OpenedLink::Symbolic(object_identity(file)?, symbolic_target(file)?)
    } else {
        OpenedLink::OtherReparsePoint
    })
}

/// The target in the reparse data of the open symbolic link `file`.
fn symbolic_target(file: &fs::File) -> io::Result<SymbolicTarget> {
    let mut data = vec![0_u8; MAXIMUM_REPARSE_DATA];
    let mut returned = 0_u32;
    // SAFETY: The handle is borrowed for the call; the output buffer is
    // writable for its length, the call writes at most that many bytes and
    // reports how many, and no overlapped structure is passed.
    let ok = unsafe {
        DeviceIoControl(
            file.as_handle().as_raw_handle(),
            GET_REPARSE_POINT,
            ptr::null(),
            0,
            data.as_mut_ptr().cast(),
            data.len() as u32,
            &raw mut returned,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    data.truncate(returned as usize);
    parse_symbolic_target(&data)
}

/// Read a symbolic link's `REPARSE_DATA_BUFFER`: the tag, the data length
/// and a reserved word, then the substitute and print names' offsets and
/// lengths in bytes into the path buffer, the flags, and the path buffer
/// in UTF-16. Every offset and length is checked against the data.
fn parse_symbolic_target(data: &[u8]) -> io::Result<SymbolicTarget> {
    let damaged = || io::Error::new(io::ErrorKind::InvalidData, "the link's data is damaged");
    let u16_at = |bytes: &[u8], at: usize| {
        bytes
            .get(at..at + 2)
            .map(|word| usize::from(u16::from_le_bytes([word[0], word[1]])))
            .ok_or_else(damaged)
    };
    let u32_at = |bytes: &[u8], at: usize| {
        bytes
            .get(at..at + 4)
            .map(|word| u32::from_le_bytes([word[0], word[1], word[2], word[3]]))
            .ok_or_else(damaged)
    };
    if u32_at(data, 0)? != SYMLINK_REPARSE_TAG {
        return Err(io::Error::other("is no longer a symbolic link"));
    }
    let length = u16_at(data, 4)?;
    let body = data.get(8..8 + length).ok_or_else(damaged)?;
    let names = body.get(12..).ok_or_else(damaged)?;
    let name = |offset: usize, length: usize| -> io::Result<Vec<u16>> {
        if !length.is_multiple_of(2) {
            return Err(damaged());
        }
        let bytes = names.get(offset..offset + length).ok_or_else(damaged)?;
        Ok(bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|unit| u16::from_le_bytes(*unit))
            .collect())
    };
    let substitute = name(u16_at(body, 0)?, u16_at(body, 2)?)?;
    let print = name(u16_at(body, 4)?, u16_at(body, 6)?)?;
    let flags = u32_at(body, 8)?;
    let name = if substitute.is_empty() {
        print
    } else {
        substitute
    };
    Ok(SymbolicTarget {
        name: std::os::windows::ffi::OsStringExt::from_wide(&name),
        relative: flags & SYMLINK_FLAG_RELATIVE != 0,
    })
}

fn object_identity(file: &fs::File) -> io::Result<FileIdentity> {
    let unsupported = || {
        io::Error::new(
            io::ErrorKind::Unsupported,
            "the filesystem does not provide a stable file identifier for this input",
        )
    };
    let mut info = FILE_ID_INFO::default();
    // SAFETY: The handle is borrowed for the call. The writable, aligned
    // buffer matches the size and layout requested by FileIdInfo.
    let success = unsafe {
        GetFileInformationByHandleEx(
            file.as_handle().as_raw_handle(),
            FileIdInfo,
            (&raw mut info).cast(),
            size_of::<FILE_ID_INFO>() as u32,
        )
    };
    if success == 0 {
        let error = io::Error::last_os_error();
        return Err(match error.raw_os_error().map(|code| code as u32) {
            Some(ERROR_INVALID_FUNCTION | ERROR_INVALID_PARAMETER | ERROR_NOT_SUPPORTED) => {
                unsupported()
            }
            _ => error,
        });
    }
    if info.FileId.Identifier == [0; 16] {
        return Err(unsupported());
    }
    Ok(FileIdentity {
        volume: info.VolumeSerialNumber,
        file: info.FileId.Identifier,
    })
}

fn filename_utf16(name: &OsStr) -> io::Result<Vec<u16>> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidInput, "expected a single filename");
    let wide: Vec<u16> = name.encode_wide().take(256).collect();
    let invalid_characters = b"/\\:<>\"|?*".map(u16::from);
    if wide.is_empty()
        || wide.len() > 255
        || wide.ends_with(&[u16::from(b'.')])
        || wide.ends_with(&[u16::from(b' ')])
        || wide
            .iter()
            .any(|unit| *unit < 32 || invalid_characters.contains(unit))
    {
        return Err(invalid());
    }
    Ok(wide)
}

fn nt_status(status: NTSTATUS) -> io::Result<()> {
    if status < 0 {
        // SAFETY: This conversion accepts any returned NTSTATUS value.
        let error = unsafe { RtlNtStatusToDosError(status) };
        return Err(io::Error::from_raw_os_error(error as i32));
    }
    Ok(())
}

/// Create a directory exclusively and return its handle with attribute access.
/// The directory inherits its access control from the opened parent, and
/// the handle reads it ([`file_inheritance`]).
pub fn create_metadata_directory(parent: &impl AsHandle, name: &str) -> io::Result<fs::File> {
    create_directory(
        parent,
        name,
        FILE_LIST_DIRECTORY
            | FILE_TRAVERSE
            | FILE_READ_ATTRIBUTES
            | FILE_WRITE_ATTRIBUTES
            | READ_CONTROL,
        FILE_ATTRIBUTE_NORMAL,
    )
}

/// Create a hidden directory exclusively for files staged on their way to
/// other folders of the volume, and return its handle. The directory
/// inherits its access control from the opened parent. The handle reads
/// that access control ([`file_inheritance`]) and can mark the directory
/// for deletion ([`discard_open_file`]); while it is open, no other handle
/// can rename or delete the directory.
pub fn create_stage_directory(parent: &impl AsHandle, name: &str) -> io::Result<fs::File> {
    create_directory(
        parent,
        name,
        FILE_LIST_DIRECTORY
            | FILE_TRAVERSE
            | FILE_READ_ATTRIBUTES
            | FILE_WRITE_ATTRIBUTES
            | READ_CONTROL
            | DELETE,
        FILE_ATTRIBUTE_HIDDEN,
    )
}

/// Open `name` in the opened parent, a directory when `directory`, to
/// remove it: its handle reads the owner and can mark it for deletion
/// ([`discard_open_file`]). A reparse point is opened itself, never
/// followed. An object that another handle holds open without letting
/// others delete it, as a stage in use and its files are held, is refused
/// with a sharing violation.
pub fn open_for_removal(
    parent: &impl AsHandle,
    name: &str,
    directory: bool,
) -> io::Result<fs::File> {
    let mut wide = filename_utf16(OsStr::new(name))?;
    let bytes = (wide.len() * size_of::<u16>()) as u16;
    let name = UNICODE_STRING {
        Length: bytes,
        MaximumLength: bytes,
        Buffer: wide.as_mut_ptr(),
    };
    let object = OBJECT_ATTRIBUTES {
        Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
        RootDirectory: parent.as_handle().as_raw_handle(),
        ObjectName: &name,
        Attributes: OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE,
        SecurityDescriptor: ptr::null(),
        SecurityQualityOfService: ptr::null(),
    };
    // A directory's handle also opens its files by name.
    let (kind, listing) = if directory {
        (FILE_DIRECTORY_FILE, FILE_LIST_DIRECTORY | FILE_TRAVERSE)
    } else {
        (FILE_NON_DIRECTORY_FILE, 0)
    };
    let mut handle = ptr::null_mut();
    let mut result = IO_STATUS_BLOCK::default();
    // SAFETY: The borrowed parent, counted UTF-16 name, object attributes
    // and writable output slots stay live throughout the synchronous call.
    // FILE_OPEN never creates anything, and the single component is never
    // resolved through a reparse point.
    let status = unsafe {
        NtCreateFile(
            &mut handle,
            listing | READ_CONTROL | DELETE | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
            &object,
            &mut result,
            ptr::null(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            FILE_OPEN,
            kind | FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
            ptr::null(),
            0,
        )
    };
    if status == STATUS_REPARSE_POINT_ENCOUNTERED {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a link or another reparse point is not removed",
        ));
    }
    nt_status(status)?;
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::other(
            "Windows returned no handle for the object",
        ));
    }
    // SAFETY: A successful NtCreateFile returned an owned handle.
    let object = unsafe { fs::File::from_raw_handle(handle) };
    if object.metadata()?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a link or another reparse point is not removed",
        ));
    }
    Ok(object)
}

fn create_directory(
    parent: &impl AsHandle,
    name: &str,
    access: u32,
    attributes: u32,
) -> io::Result<fs::File> {
    let mut wide = filename_utf16(OsStr::new(name))?;
    let bytes = (wide.len() * size_of::<u16>()) as u16;
    let name = UNICODE_STRING {
        Length: bytes,
        MaximumLength: bytes,
        Buffer: wide.as_mut_ptr(),
    };
    let object = OBJECT_ATTRIBUTES {
        Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
        RootDirectory: parent.as_handle().as_raw_handle(),
        ObjectName: &name,
        Attributes: OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE,
        SecurityDescriptor: ptr::null(),
        SecurityQualityOfService: ptr::null(),
    };
    let mut handle = ptr::null_mut();
    let mut result = IO_STATUS_BLOCK::default();
    // SAFETY: The borrowed parent, counted UTF-16 name, object attributes
    // and writable output slots stay live throughout the synchronous call.
    // FILE_CREATE refuses an existing leaf. The single component is never
    // resolved through a reparse point.
    // Match cap-std's directory sharing so operations that use the held
    // directory's path cannot race with a rename or deletion of that directory.
    let status = unsafe {
        NtCreateFile(
            &mut handle,
            access | SYNCHRONIZE,
            &object,
            &mut result,
            ptr::null(),
            attributes,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            FILE_CREATE,
            FILE_DIRECTORY_FILE | FILE_SYNCHRONOUS_IO_NONALERT,
            ptr::null(),
            0,
        )
    };
    if status == STATUS_REPARSE_POINT_ENCOUNTERED {
        return Err(io::Error::from_raw_os_error(ERROR_ALREADY_EXISTS as i32));
    }
    nt_status(status)?;
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::other(
            "Windows returned no handle for the created directory",
        ));
    }
    // SAFETY: A successful NtCreateFile returned an owned directory handle.
    Ok(unsafe { fs::File::from_raw_handle(handle) })
}

/// Rename a complete staged file over `name` in the opened directory.
/// Both handles remain borrowed while Windows performs the operation.
pub fn replace_open_file(
    file: &impl AsHandle,
    parent: &impl AsHandle,
    name: &str,
) -> io::Result<()> {
    rename_open_file(file, parent, OsStr::new(name), true)
}

/// Publish a complete staged file in the opened directory with no replacement.
pub fn publish_open_file(
    file: &impl AsHandle,
    parent: &impl AsHandle,
    name: &OsStr,
) -> io::Result<()> {
    rename_open_file(file, parent, name, false)
}

fn rename_open_file(
    file: &impl AsHandle,
    parent: &impl AsHandle,
    name: &OsStr,
    replace: bool,
) -> io::Result<()> {
    let mut wide = filename_utf16(name)?;
    let name_bytes = (wide.len() * size_of::<u16>()) as u32;
    wide.push(0);
    let bytes = size_of::<FILE_RENAME_INFORMATION>() + wide.len() * size_of::<u16>();
    const { assert!(align_of::<usize>() >= align_of::<FILE_RENAME_INFORMATION>()) };
    let mut buffer = vec![0_usize; bytes.div_ceil(size_of::<usize>())];
    let info = buffer.as_mut_ptr().cast::<FILE_RENAME_INFORMATION>();
    let mut result = IO_STATUS_BLOCK::default();
    // SAFETY: The buffer has the structure's alignment and includes enough
    // initialized storage for its fields and the NUL-terminated filename.
    // The length describes UTF-16 bytes before the NUL. Both file handles
    // and the buffer remain valid for the synchronous API call.
    let status = unsafe {
        (*info).Anonymous.ReplaceIfExists = replace;
        (*info).RootDirectory = parent.as_handle().as_raw_handle();
        (*info).FileNameLength = name_bytes;
        ptr::copy_nonoverlapping(
            wide.as_ptr(),
            ptr::addr_of_mut!((*info).FileName).cast(),
            wide.len(),
        );
        NtSetInformationFile(
            file.as_handle().as_raw_handle(),
            &mut result,
            info.cast(),
            bytes as u32,
            FileRenameInformation,
        )
    };
    nt_status(status)
}

/// Space on one volume, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VolumeSpace {
    /// What this user can still write, after disk quotas.
    pub available: u64,
    /// The size of the volume.
    pub total: u64,
}

/// Space on the volume that holds `file`, or `None` when the volume reports
/// no size and so says nothing about its free space.
pub fn volume_space(file: &impl AsHandle) -> io::Result<Option<VolumeSpace>> {
    let mut info = FILE_FS_FULL_SIZE_INFORMATION::default();
    let mut result = IO_STATUS_BLOCK::default();
    // SAFETY: The handle is borrowed for the synchronous call, and `info` is
    // a writable structure of the length passed. The query needs no access
    // right on the handle.
    let status = unsafe {
        NtQueryVolumeInformationFile(
            file.as_handle().as_raw_handle(),
            &mut result,
            ptr::addr_of_mut!(info).cast(),
            size_of::<FILE_FS_FULL_SIZE_INFORMATION>() as u32,
            FileFsFullSizeInformation,
        )
    };
    nt_status(status)?;
    let unit = u64::from(info.SectorsPerAllocationUnit) * u64::from(info.BytesPerSector);
    let bytes = |units: i64| u64::try_from(units).unwrap_or(0).saturating_mul(unit);
    let total = bytes(info.TotalAllocationUnits);
    Ok((total > 0).then(|| VolumeSpace {
        available: bytes(info.CallerAvailableAllocationUnits),
        total,
    }))
}

/// Whether the volume that holds `file` is remote: a share reached through a
/// network redirector such as SMB, NFS or WebDAV, under a UNC path, a mapped
/// drive letter or a link, or a Hyper-V container share.
pub fn remote_volume(file: &impl AsHandle) -> io::Result<bool> {
    let mut info = FILE_FS_DEVICE_INFORMATION::default();
    let mut result = IO_STATUS_BLOCK::default();
    // SAFETY: The handle is borrowed for the synchronous call, and `info` is
    // a writable structure of the length passed. The query needs no access
    // right on the handle.
    let status = unsafe {
        NtQueryVolumeInformationFile(
            file.as_handle().as_raw_handle(),
            &mut result,
            ptr::addr_of_mut!(info).cast(),
            size_of::<FILE_FS_DEVICE_INFORMATION>() as u32,
            FileFsDeviceInformation,
        )
    };
    nt_status(status)?;
    Ok(info.Characteristics & (FILE_REMOTE_DEVICE | FILE_REMOTE_DEVICE_VSMB) != 0)
}

/// Mark this staged file for deletion when its handles close.
pub fn discard_open_file(file: &impl AsHandle) -> io::Result<()> {
    let info = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: `info` has the requested layout and remains live for the call.
    // The borrowed file handle remains valid until the operation returns.
    let ok = unsafe {
        SetFileInformationByHandle(
            file.as_handle().as_raw_handle(),
            FileDispositionInfo,
            ptr::from_ref(&info).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Remove the file or empty folder behind `item`, also a read-only one, as
/// the other systems do. Its name is free once the handle closes, even while
/// another program still has the file open.
pub fn remove_open_item(item: &fs::File) -> io::Result<()> {
    let info = FILE_DISPOSITION_INFO_EX {
        Flags: FILE_DISPOSITION_FLAG_DELETE
            | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS
            | FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE,
    };
    // SAFETY: `info` has the requested layout and remains live for the call.
    // The borrowed file handle remains valid until the operation returns.
    let ok = unsafe {
        SetFileInformationByHandle(
            item.as_raw_handle(),
            FileDispositionInfoEx,
            ptr::from_ref(&info).cast(),
            size_of::<FILE_DISPOSITION_INFO_EX>() as u32,
        )
    };
    if ok != 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    // FAT, some servers and Windows before version 1809.
    let unsupported = [
        ERROR_INVALID_PARAMETER,
        ERROR_NOT_SUPPORTED,
        ERROR_INVALID_FUNCTION,
    ];
    if is_one_of(&error, &unsupported) {
        remove_without_flags(item)
    } else {
        Err(error)
    }
}

fn is_one_of(error: &io::Error, codes: &[u32]) -> bool {
    codes
        .iter()
        .any(|&code| error.raw_os_error() == Some(code as i32))
}

/// [`remove_open_item`] on a file system that knows no flags for it: the
/// read-only attribute goes first, and comes back if the item then stays.
fn remove_without_flags(item: &fs::File) -> io::Result<()> {
    let Err(error) = discard_open_file(item) else {
        return Ok(());
    };
    let attributes = file_attributes(item)?;
    if !is_one_of(&error, &[ERROR_ACCESS_DENIED]) || attributes & FILE_ATTRIBUTE_READONLY == 0 {
        return Err(error);
    }
    set_attributes(item, attributes & !FILE_ATTRIBUTE_READONLY)?;
    discard_open_file(item).inspect_err(|_| {
        let _ = set_attributes(item, attributes);
    })
}

fn set_attributes(item: &fs::File, attributes: u32) -> io::Result<()> {
    // Zero means no change, here for the times.
    let info = FILE_BASIC_INFO {
        FileAttributes: match attributes {
            0 => FILE_ATTRIBUTE_NORMAL,
            attributes => attributes,
        },
        ..FILE_BASIC_INFO::default()
    };
    // SAFETY: `info` has the requested layout and remains live for the call.
    // The borrowed file handle remains valid until the operation returns.
    let ok = unsafe {
        SetFileInformationByHandle(
            item.as_raw_handle(),
            FileBasicInfo,
            ptr::from_ref(&info).cast(),
            size_of::<FILE_BASIC_INFO>() as u32,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// A security identifier copied out of the buffer that returned it, in
/// storage aligned for its 32-bit subauthorities.
struct Sid {
    words: Vec<u32>,
}

impl Sid {
    /// Copy the SID at `sid`, which must point into a live buffer that
    /// Windows filled.
    fn copy(sid: PSID) -> io::Result<Self> {
        // SAFETY: The caller passes a pointer into a token buffer that is
        // still alive; IsValidSid only reads the structure it describes.
        if sid.is_null() || unsafe { IsValidSid(sid) } == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Windows returned an invalid security identifier",
            ));
        }
        // SAFETY: The SID was validated above.
        let length = unsafe { GetLengthSid(sid) } as usize;
        let mut words = vec![0_u32; length.div_ceil(size_of::<u32>())];
        // SAFETY: The source holds `length` bytes, the destination at least
        // as many, and the two allocations do not overlap.
        unsafe {
            ptr::copy_nonoverlapping(sid.cast::<u8>(), words.as_mut_ptr().cast::<u8>(), length);
        }
        Ok(Self { words })
    }

    /// The SID for a call that only reads it; `self` outlives the call.
    fn as_psid(&self) -> PSID {
        self.words.as_ptr().cast_mut().cast()
    }

    fn length(&self) -> usize {
        // SAFETY: The words hold a SID that `copy` validated.
        unsafe { GetLengthSid(self.as_psid()) as usize }
    }
}

/// The access token of this process, closed on drop.
struct Token(HANDLE);

impl Drop for Token {
    fn drop(&mut self) {
        // SAFETY: The handle came from OpenProcessToken and is closed once.
        unsafe { CloseHandle(self.0) };
    }
}

impl Token {
    fn open() -> io::Result<Self> {
        let mut handle = ptr::null_mut();
        // SAFETY: GetCurrentProcess returns a pseudo handle that needs no
        // closing, and the output slot is writable for the call.
        if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut handle) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(handle))
    }

    /// One information class of the token, in a pointer-aligned buffer.
    fn information(&self, class: TOKEN_INFORMATION_CLASS) -> io::Result<Vec<usize>> {
        let mut needed = 0_u32;
        // SAFETY: A null buffer of length zero only asks for the size; the
        // call fails with ERROR_INSUFFICIENT_BUFFER and writes `needed`.
        unsafe { GetTokenInformation(self.0, class, ptr::null_mut(), 0, &mut needed) };
        if needed == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut buffer = vec![0_usize; (needed as usize).div_ceil(size_of::<usize>())];
        let length = u32::try_from(buffer.len() * size_of::<usize>())
            .map_err(|_| io::Error::other("token information is too large"))?;
        // SAFETY: The buffer is writable, aligned for the pointers in the
        // token structures, and at least `needed` bytes long.
        let ok = unsafe {
            GetTokenInformation(
                self.0,
                class,
                buffer.as_mut_ptr().cast(),
                length,
                &mut needed,
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(buffer)
    }

    /// The user the process runs as.
    fn user(&self) -> io::Result<Sid> {
        let buffer = self.information(TokenUser)?;
        // SAFETY: GetTokenInformation wrote a TOKEN_USER at the start of the
        // aligned buffer; its SID points into the same live buffer.
        let user = unsafe { &*buffer.as_ptr().cast::<TOKEN_USER>() };
        Sid::copy(user.User.Sid)
    }

    /// The owner given to objects this process creates: the user, or the
    /// Administrators group in an elevated process.
    fn default_owner(&self) -> io::Result<Sid> {
        let buffer = self.information(TokenOwner)?;
        // SAFETY: As in `user`, for a TOKEN_OWNER.
        let owner = unsafe { &*buffer.as_ptr().cast::<TOKEN_OWNER>() };
        Sid::copy(owner.Owner)
    }
}

/// Memory that a security API allocated with LocalAlloc, freed on drop.
struct LocalMemory(*mut core::ffi::c_void);

impl Drop for LocalMemory {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: The pointer came from a LocalAlloc in a security API
            // call and is freed once.
            unsafe { LocalFree(self.0) };
        }
    }
}

/// The current user's security identifier in its string form, such as
/// `S-1-5-21-…`, for a record that names who owns a folder.
pub fn current_user_sid() -> io::Result<String> {
    let user = Token::open()?.user()?;
    let mut text = ptr::null_mut();
    // SAFETY: The SID is valid and outlives the call; the output receives a
    // LocalAlloc'd, NUL-terminated string that `LocalMemory` frees.
    if unsafe { ConvertSidToStringSidW(user.as_psid(), &mut text) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let memory = LocalMemory(text.cast());
    let mut length = 0;
    // SAFETY: The string is NUL-terminated, so every unit read up to the
    // terminator lies inside the allocation.
    while unsafe { *text.add(length) } != 0 {
        length += 1;
    }
    // SAFETY: `length` units before the terminator were just read.
    let units = unsafe { std::slice::from_raw_parts(text, length) };
    let sid = String::from_utf16_lossy(units);
    drop(memory);
    Ok(sid)
}

/// Open a directory to read and change its owner and access list, without
/// following a final reparse point. Anything other than a plain directory
/// is refused.
pub fn open_directory_security(path: &Path) -> io::Result<fs::File> {
    let directory = fs::File::options()
        .access_mode(READ_CONTROL | WRITE_DAC | FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let metadata = directory.metadata()?;
    if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 || !metadata.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a directory, not a link or another reparse point",
        ));
    }
    Ok(directory)
}

/// Give the open directory one protected access entry: full control for
/// the current user, inherited by every file and folder created in it.
/// Entries the parent would pass on are not inherited. The handle needs
/// `WRITE_DAC`; see [`open_directory_security`].
pub fn make_private_directory(directory: &impl AsHandle) -> io::Result<()> {
    let user = Token::open()?.user()?;
    let size = (size_of::<ACL>() + size_of::<ACCESS_ALLOWED_ACE>() - size_of::<u32>()
        + user.length())
    .next_multiple_of(size_of::<u32>());
    let length = u32::try_from(size).map_err(|_| io::Error::other("access list is too large"))?;
    let mut acl = vec![0_u32; size / size_of::<u32>()];
    // SAFETY: The buffer is DWORD-aligned and `size` bytes long: the ACL
    // header and one ACCESS_ALLOWED_ACE whose SID replaces `SidStart`.
    if unsafe { InitializeAcl(acl.as_mut_ptr().cast(), length, ACL_REVISION) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: The ACL was initialized with room for this entry, and the SID
    // is valid and outlives the call.
    let added = unsafe {
        AddAccessAllowedAceEx(
            acl.as_mut_ptr().cast(),
            ACL_REVISION,
            OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE,
            FILE_ALL_ACCESS,
            user.as_psid(),
        )
    };
    if added == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: The handle is borrowed for the synchronous call and the ACL
    // buffer stays live through it. No owner, group or SACL is passed.
    let status = unsafe {
        SetSecurityInfo(
            directory.as_handle().as_raw_handle(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            ptr::null_mut(),
            ptr::null_mut(),
            acl.as_ptr().cast(),
            ptr::null(),
        )
    };
    if status != 0 {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    Ok(())
}

/// Whether the open object's owner is the current user, or the owner this
/// process gives the objects it creates. The handle needs `READ_CONTROL`,
/// which a handle opened for reading has.
pub fn owned_by_current_user(object: &impl AsHandle) -> io::Result<bool> {
    let token = Token::open()?;
    let (user, default_owner) = (token.user()?, token.default_owner()?);
    let mut owner: PSID = ptr::null_mut();
    let mut descriptor: PSECURITY_DESCRIPTOR = ptr::null_mut();
    // SAFETY: The handle is borrowed for the call and the output slots are
    // writable. The owner pointer points into the descriptor, which
    // `LocalMemory` frees after the comparison.
    let status = unsafe {
        GetSecurityInfo(
            object.as_handle().as_raw_handle(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION,
            &mut owner,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            &mut descriptor,
        )
    };
    if status != 0 {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    let descriptor = LocalMemory(descriptor);
    // SAFETY: Both SIDs are valid while their storage, including the live
    // descriptor, exists.
    let owned = !owner.is_null()
        && unsafe {
            EqualSid(owner, user.as_psid()) != 0 || EqualSid(owner, default_owner.as_psid()) != 0
        };
    drop(descriptor);
    Ok(owned)
}

/// What a file created in the open directory inherits from it: the access
/// entries and the integrity label that pass to files, in their order,
/// without the flags that say how they pass. A file renamed into another
/// directory keeps what it got where it was created, so a staged file has,
/// renamed into a directory, what a file created there gets when the two
/// directories give the same. The handle needs `READ_CONTROL`, which a
/// handle opened for reading has. A volume that keeps no access control
/// gives nothing.
pub fn file_inheritance(directory: &impl AsHandle) -> io::Result<Vec<u8>> {
    let mut access: *mut ACL = ptr::null_mut();
    let mut label: *mut ACL = ptr::null_mut();
    let mut descriptor: PSECURITY_DESCRIPTOR = ptr::null_mut();
    // SAFETY: The handle is borrowed for the call and the output slots are
    // writable. Both lists point into the descriptor, which `LocalMemory`
    // frees after they are read.
    let status = unsafe {
        GetSecurityInfo(
            directory.as_handle().as_raw_handle(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | LABEL_SECURITY_INFORMATION,
            ptr::null_mut(),
            ptr::null_mut(),
            &mut access,
            &mut label,
            &mut descriptor,
        )
    };
    if matches!(status, ERROR_INVALID_FUNCTION | ERROR_NOT_SUPPORTED) {
        return Ok(Vec::new());
    }
    if status != 0 {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    let descriptor = LocalMemory(descriptor);
    if descriptor.0.is_null() {
        return Err(invalid_acl());
    }
    // The descriptor may come from another machine, as for a folder on a
    // share, so its offsets and sizes are checked against the block that
    // holds it before anything reads through them.
    // SAFETY: GetSecurityInfo returned the descriptor in a block from
    // LocalAlloc, which the LocalMemory guard keeps live.
    let allocated = unsafe { LocalSize(descriptor.0) };
    let checked = u32::try_from(allocated).map_err(|_| invalid_acl())?;
    // SAFETY: The block holds `allocated` bytes, and the call reads no more
    // than the length it is given.
    if allocated == 0 || !unsafe { RtlValidRelativeSecurityDescriptor(descriptor.0, checked, 0) } {
        return Err(invalid_acl());
    }
    // SAFETY: The descriptor is a valid self-relative descriptor inside the
    // live block, so its length is defined; it is kept within the block.
    let descriptor_size =
        (unsafe { GetSecurityDescriptorLength(descriptor.0) } as usize).min(allocated);
    let mut inherited = Vec::new();
    for (list, acl) in [(0_u8, access), (1, label)] {
        inherited.push(list);
        if acl.is_null() {
            continue;
        }
        let header_size = size_of::<ACL>();
        let remaining = acl
            .addr()
            .checked_sub(descriptor.0.addr())
            .and_then(|offset| descriptor_size.checked_sub(offset))
            .filter(|&remaining| remaining >= header_size)
            .ok_or_else(invalid_acl)?;
        let mut info = ACL_SIZE_INFORMATION::default();
        // SAFETY: The ACL lies inside the descriptor, whose offsets and sizes
        // were checked against its block, and info is writable for the
        // requested structure.
        let status = unsafe {
            GetAclInformation(
                acl,
                ptr::from_mut(&mut info).cast(),
                size_of::<ACL_SIZE_INFORMATION>() as u32,
                AclSizeInformation,
            )
        };
        if status == 0 {
            return Err(io::Error::last_os_error());
        }
        let used = info.AclBytesInUse as usize;
        if !(header_size..=remaining).contains(&used) {
            return Err(invalid_acl());
        }
        // SAFETY: The entries occupy the bytes after the header through
        // AclBytesInUse, which the check above keeps within the descriptor's
        // length, itself within the live block.
        let entries = unsafe {
            std::slice::from_raw_parts(acl.cast::<u8>().add(header_size), used - header_size)
        };
        append_inherited_entries(entries, info.AceCount, &mut inherited)?;
    }
    drop(descriptor);
    Ok(inherited)
}

fn invalid_acl() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid Windows access list")
}

fn append_inherited_entries(
    mut entries: &[u8],
    count: u32,
    inherited: &mut Vec<u8>,
) -> io::Result<()> {
    const HOW_IT_PASSES: u32 = OBJECT_INHERIT_ACE
        | CONTAINER_INHERIT_ACE
        | NO_PROPAGATE_INHERIT_ACE
        | INHERIT_ONLY_ACE
        | INHERITED_ACE;
    const HEADER_SIZE: usize = size_of::<ACE_HEADER>();
    for _ in 0..count {
        let &[kind, flags, low, high] = entries
            .first_chunk::<HEADER_SIZE>()
            .ok_or_else(invalid_acl)?;
        let length = usize::from(u16::from_le_bytes([low, high]));
        // Windows needs only the older and object entries to be a multiple
        // of 4 bytes long; callback and label entries may end on 2.
        if length < HEADER_SIZE {
            return Err(invalid_acl());
        }
        let (entry, rest) = entries.split_at_checked(length).ok_or_else(invalid_acl)?;
        if u32::from(flags) & OBJECT_INHERIT_ACE != 0 {
            inherited.push(kind);
            inherited.push((u32::from(flags) & !HOW_IT_PASSES) as u8);
            inherited.extend_from_slice(&entry[2..]);
        }
        entries = rest;
    }
    if !entries.is_empty() {
        return Err(invalid_acl());
    }
    Ok(())
}

#[cfg(test)]
mod symbolic_target_tests {
    use super::*;

    /// A `REPARSE_DATA_BUFFER` of a symbolic link with these names.
    fn reparse_data(substitute: &str, print: &str, flags: u32) -> Vec<u8> {
        let wide =
            |text: &str| -> Vec<u8> { text.encode_utf16().flat_map(u16::to_le_bytes).collect() };
        let (substitute, print) = (wide(substitute), wide(print));
        let mut body = Vec::new();
        for value in [0, substitute.len(), substitute.len(), print.len()] {
            body.extend_from_slice(&(value as u16).to_le_bytes());
        }
        body.extend_from_slice(&flags.to_le_bytes());
        body.extend_from_slice(&substitute);
        body.extend_from_slice(&print);
        let mut data = SYMLINK_REPARSE_TAG.to_le_bytes().to_vec();
        data.extend_from_slice(&(body.len() as u16).to_le_bytes());
        data.extend_from_slice(&[0, 0]);
        data.extend_from_slice(&body);
        data
    }

    #[test]
    fn the_substitute_name_and_the_relative_flag_are_read() {
        let target = |substitute: &str, print: &str, flags| {
            parse_symbolic_target(&reparse_data(substitute, print, flags)).unwrap()
        };
        assert_eq!(
            target(r"\??\C:\Windows\win.ini", r"C:\Windows\win.ini", 0),
            SymbolicTarget {
                name: r"\??\C:\Windows\win.ini".into(),
                relative: false,
            }
        );
        assert_eq!(
            target(r"UNC\notes.txt", r"UNC\notes.txt", SYMLINK_FLAG_RELATIVE),
            SymbolicTarget {
                name: r"UNC\notes.txt".into(),
                relative: true,
            }
        );
        // The print name is for display: the substitute name is followed.
        assert_eq!(
            target(r"\??\D:\other", r"C:\shown", 0).name,
            std::ffi::OsString::from(r"\??\D:\other")
        );
        assert_eq!(
            target("", r"C:\shown", 0).name,
            std::ffi::OsString::from(r"C:\shown")
        );
    }

    #[test]
    fn damaged_or_foreign_reparse_data_is_refused() {
        let data = reparse_data(r"\??\C:\x", r"C:\x", 0);
        for length in [0, 4, 8, 19, data.len() - 1] {
            assert!(parse_symbolic_target(&data[..length]).is_err(), "{length}");
        }
        let mut junction = data.clone();
        junction[..4].copy_from_slice(&0xA000_0003_u32.to_le_bytes());
        assert!(parse_symbolic_target(&junction).is_err());
        let mut odd = data;
        odd[10] = 3;
        assert!(parse_symbolic_target(&odd).is_err());
    }
}

#[cfg(test)]
mod removal_tests {
    use super::*;

    type Remove = fn(&fs::File) -> io::Result<()>;

    fn read_only(path: &Path) {
        let mut permissions = fs::metadata(path).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(path, permissions).unwrap();
    }

    /// The second way is for a file system without the flags, and works on
    /// one with them too.
    #[test]
    fn a_read_only_item_is_removed_with_and_without_the_flags() {
        let ways: [(&str, Remove); 2] = [
            ("flags", remove_open_item),
            ("no flags", remove_without_flags),
        ];
        for (name, remove) in ways {
            let folder = std::env::temp_dir().join(format!(
                "arcforge-remove-{}-{}",
                std::process::id(),
                name.len()
            ));
            fs::create_dir_all(&folder).unwrap();
            for item in ["plain.txt", "read only.txt"] {
                let file = folder.join(item);
                fs::write(&file, b"data").unwrap();
                if item.starts_with("read") {
                    read_only(&file);
                }
                let removed = remove(&open_to_move(&file).unwrap());
                assert!(removed.is_ok(), "{name}: {item}: {removed:?}");
                assert!(!file.exists(), "{name}: {item}");
            }
            // A folder with something in it stays as it was.
            let file = folder.join("left.txt");
            fs::write(&file, b"data").unwrap();
            read_only(&folder);
            assert!(remove(&open_to_move(&folder).unwrap()).is_err(), "{name}");
            assert!(file.exists(), "{name}");
            assert!(
                fs::metadata(&folder).unwrap().permissions().readonly(),
                "{name}"
            );
            fs::remove_file(&file).unwrap();
            let removed = remove(&open_to_move(&folder).unwrap());
            assert!(removed.is_ok(), "{name}: {removed:?}");
            assert!(!folder.exists(), "{name}");
        }
    }

    /// Another program, such as a virus scanner, has the file open and lets
    /// others delete it. Its folder must be empty afterward.
    #[test]
    fn an_open_file_leaves_its_folder() {
        let folder =
            std::env::temp_dir().join(format!("arcforge-remove-open-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("open.txt");
        fs::write(&file, b"data").unwrap();
        let other = fs::File::open(&file).unwrap();
        remove_open_item(&open_to_move(&file).unwrap()).unwrap();
        remove_open_item(&open_to_move(&folder).unwrap()).unwrap();
        assert!(!folder.exists());
        drop(other);
    }
}

#[cfg(test)]
mod file_inheritance_tests {
    use super::*;

    #[test]
    fn file_inheritance_keeps_entry_order_and_clears_only_inheritance_flags() {
        let flags = (OBJECT_INHERIT_ACE | INHERITED_ACE) as u8 | 0x40;
        let entries = [
            1,
            flags,
            8,
            0,
            1,
            0,
            0,
            0,
            0,
            CONTAINER_INHERIT_ACE as u8,
            8,
            0,
            2,
            0,
            0,
            0,
            0,
            OBJECT_INHERIT_ACE as u8,
            8,
            0,
            3,
            0,
            0,
            0,
        ];
        let mut inherited = Vec::new();
        append_inherited_entries(&entries, 3, &mut inherited).unwrap();
        assert_eq!(
            inherited,
            [1, 0x40, 8, 0, 1, 0, 0, 0, 0, 0, 8, 0, 3, 0, 0, 0]
        );
    }

    #[test]
    fn an_entry_ending_on_two_bytes_is_read_whole() {
        // A callback entry of 6 bytes, then an ordinary one.
        let flags = OBJECT_INHERIT_ACE as u8;
        let entries = [9, flags, 6, 0, 7, 0, 0, flags, 8, 0, 1, 0, 0, 0];
        let mut inherited = Vec::new();
        append_inherited_entries(&entries, 2, &mut inherited).unwrap();
        assert_eq!(inherited, [9, 0, 6, 0, 7, 0, 0, 0, 8, 0, 1, 0, 0, 0]);
    }

    #[test]
    fn inconsistent_access_list_sizes_are_rejected() {
        let flags = OBJECT_INHERIT_ACE as u8;
        for (entries, count) in [
            (&[0, flags, 8][..], 1),
            (&[0, flags, 0, 0][..], 1),
            (&[0, flags, 8, 0][..], 1),
            (&[0, flags, 4, 0][..], 2),
            (&[0, flags, 4, 0][..], 0),
        ] {
            let error = append_inherited_entries(entries, count, &mut Vec::new()).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        }
    }
}
