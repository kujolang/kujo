//! Windows NT handle-relative publication. cap-std's Windows rename/link/remove
//! helpers reconstruct paths, so they must not be used at this boundary.
//! ABI contracts: Microsoft NtCreateFile (winternl.h), FILE_RENAME_INFORMATION
//! (ntifs.h), and FILE_DISPOSITION_INFORMATION (ntddk.h).
use cap_std::{ambient_authority, fs::Dir};
use std::ffi::{c_void, OsStr};
use std::fs::File;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle};

#[repr(C)]
struct UnicodeString {
    length: u16,
    maximum_length: u16,
    buffer: *mut u16,
}
#[repr(C)]
struct ObjectAttributes {
    length: u32,
    root: *mut c_void,
    name: *mut UnicodeString,
    attributes: u32,
    security_descriptor: *mut c_void,
    security_qos: *mut c_void,
}
#[repr(C)]
struct IoStatus {
    status: usize,
    information: usize,
}
#[repr(C)]
struct RenameInformation {
    // FILE_RENAME_INFORMATION overlays BOOLEAN ReplaceIfExists with ULONG Flags.
    flags: u32,
    root: *mut c_void,
    name_length: u32,
    name: [u16; 1],
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtCreateFile(
        handle: *mut *mut c_void,
        access: u32,
        attributes: *mut ObjectAttributes,
        status: *mut IoStatus,
        allocation: *mut i64,
        file_attributes: u32,
        share: u32,
        disposition: u32,
        options: u32,
        ea: *mut c_void,
        ea_length: u32,
    ) -> i32;
    fn NtSetInformationFile(
        handle: *mut c_void,
        status: *mut IoStatus,
        information: *mut c_void,
        length: u32,
        class: u32,
    ) -> i32;
    fn RtlNtStatusToDosError(status: i32) -> u32;
}

fn status_result(status: i32) -> io::Result<()> {
    if status >= 0 {
        Ok(())
    } else {
        // SAFETY: RtlNtStatusToDosError accepts any NTSTATUS value.
        Err(io::Error::from_raw_os_error(unsafe { RtlNtStatusToDosError(status) } as i32))
    }
}

// Both NT paths use a single UnicodeString-sized component. Bound the byte
// length before allocating the rename buffer or narrowing any ABI fields.
fn component_bytes(wide: &[u16]) -> io::Result<u16> {
    u16::try_from(std::mem::size_of_val(wide))
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "component too long"))
}

fn open_at(
    parent: &File,
    name: &OsStr,
    access: u32,
    disposition: u32,
    directory: bool,
) -> io::Result<File> {
    open_at_with_security(parent, name, access, disposition, directory, None)
}

fn open_at_with_security(
    parent: &File,
    name: &OsStr,
    access: u32,
    disposition: u32,
    directory: bool,
    security: Option<&LocalDescriptor>,
) -> io::Result<File> {
    let mut wide: Vec<u16> = name.encode_wide().collect();
    let bytes = component_bytes(&wide)?;
    let mut unicode =
        UnicodeString { length: bytes, maximum_length: bytes, buffer: wide.as_mut_ptr() };
    let mut attrs = ObjectAttributes {
        length: std::mem::size_of::<ObjectAttributes>() as u32,
        root: parent.as_raw_handle(),
        name: &mut unicode,
        attributes: 0x40,
        security_descriptor: security.map_or(std::ptr::null_mut(), |sd| sd.0),
        security_qos: std::ptr::null_mut(),
    };
    let mut status = IoStatus { status: 0, information: 0 };
    let mut handle = std::ptr::null_mut();
    // Synchronous + OPEN_REPARSE_POINT: open the entry, never its reparse target.
    let options = 0x20 | 0x0020_0000 | if directory { 1 } else { 0x40 };
    // SAFETY: all structures/buffers remain alive for the synchronous call. The
    // returned handle is adopted exactly once only after successful completion.
    let result = unsafe {
        NtCreateFile(
            &mut handle,
            access,
            &mut attrs,
            &mut status,
            std::ptr::null_mut(),
            if directory { 0x10 } else { 0x80 },
            7,
            disposition,
            options,
            std::ptr::null_mut(),
            0,
        )
    };
    status_result(result)?;
    Ok(unsafe { File::from_raw_handle(handle) })
}

// Existing confined writes retain the legacy FileRenameInformation contract.
// Snapshots must additionally permit readers to finish on a replaced inode.
enum Rename {
    Confined(bool),
    Snapshot,
}

fn publish(file: &File, directory: &File, name: &OsStr, mode: Rename) -> io::Result<()> {
    // Microsoft FILE_RENAME_INFORMATION flags and FILE_INFORMATION_CLASS.
    // We never request IGNORE_READONLY_ATTRIBUTE or BYPASS_ACCESS_CHECK.
    let (class, flags) = match mode {
        Rename::Confined(overwrite) => (10, u32::from(overwrite)),
        Rename::Snapshot => (65, 0x01 | 0x02), // REPLACE_IF_EXISTS | POSIX_SEMANTICS
    };
    let wide: Vec<u16> = name.encode_wide().collect();
    let bytes = component_bytes(&wide)?;
    let length = std::mem::size_of::<RenameInformation>() + usize::from(bytes);
    // usize storage guarantees alignment for the variable-length NT structure.
    let mut storage = vec![0usize; length.div_ceil(std::mem::size_of::<usize>())];
    let info = storage.as_mut_ptr().cast::<RenameInformation>();
    let mut status = IoStatus { status: 0, information: 0 };
    // SAFETY: storage is aligned and large enough for the header and UTF-16 name.
    // RootDirectory is the retained destination handle, not a reconstructed path.
    let result = unsafe {
        (*info).flags = flags;
        (*info).root = directory.as_raw_handle();
        (*info).name_length = u32::from(bytes);
        std::ptr::copy_nonoverlapping(
            wide.as_ptr(),
            std::ptr::addr_of_mut!((*info).name).cast::<u16>(),
            wide.len(),
        );
        NtSetInformationFile(file.as_raw_handle(), &mut status, info.cast(), length as u32, class)
    };
    status_result(result)
}

fn discard(file: &File) -> io::Result<()> {
    let mut delete: u8 = 1;
    let mut status = IoStatus { status: 0, information: 0 };
    // SAFETY: FileDispositionInformation takes one BOOLEAN; this marks only the
    // opened temporary file for deletion when its last handle closes.
    status_result(unsafe {
        NtSetInformationFile(
            file.as_raw_handle(),
            &mut status,
            (&mut delete as *mut u8).cast(),
            1,
            13,
        )
    })
}

pub(super) fn write(
    root: &str,
    components: &[&OsStr],
    overwrite: bool,
    mut hook: impl FnMut(&str),
    write_payload: impl FnOnce(&mut File) -> Result<(), String>,
) -> Result<(), String> {
    let error = |stage: &str, e: io::Error| format!("write_file_atomic_beneath[{stage}]: {e}");
    let mut directory = Dir::open_ambient_dir(root, ambient_authority())
        .map_err(|e| error("root_open_failed", e))?
        .into_std_file();
    for component in &components[..components.len() - 1] {
        // FILE_OPEN_IF, directory traversal + attributes + synchronous access.
        let next = open_at(&directory, component, 0x0010_00a1, 3, true)
            .map_err(|e| error("component_rejected", e))?;
        let metadata = next.metadata().map_err(|e| error("component_metadata_failed", e))?;
        if !metadata.is_dir() || metadata.file_attributes() & 0x400 != 0 {
            return Err("write_file_atomic_beneath[component_rejected]: reparse parent".into());
        }
        directory = next;
    }
    hook("parent_opened");
    let temporary = format!(".kujo-beneath-{}.tmp", uuid::Uuid::new_v4());
    // GENERIC_WRITE | DELETE | SYNCHRONIZE | FILE_READ_ATTRIBUTES; FILE_CREATE.
    let mut file = open_at(&directory, OsStr::new(&temporary), 0x4011_0080, 2, false)
        .map_err(|e| error("temporary_create_failed", e))?;
    let result = (|| {
        write_payload(&mut file)?;
        file.sync_all().map_err(|e| error("sync_failed", e))?;
        hook("before_publish");
        let target = components[components.len() - 1];
        match open_at(&directory, target, 0x0010_0080, 1, false) {
            Ok(existing) => {
                let metadata =
                    existing.metadata().map_err(|e| error("target_metadata_failed", e))?;
                if !metadata.is_file() || metadata.file_attributes() & 0x400 != 0 {
                    return Err(
                        "write_file_atomic_beneath[target_rejected]: not a regular file".into()
                    );
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(error("target_rejected", e)),
        }
        publish(&file, &directory, target, Rename::Confined(overwrite))
            .map_err(|e| error("publish_failed", e))
    })();
    if let Err(original) = result {
        if let Err(cleanup) = discard(&file) {
            return Err(format!(
                "write_file_atomic_beneath[cleanup_failed]: {cleanup}; original: {original}"
            ));
        }
        return Err(original);
    }
    Ok(())
}

// Both ConvertStringSecurityDescriptorToSecurityDescriptorW and GetSecurityInfo
// return LocalAlloc-owned descriptors. Never free a pointer into one of them.
struct LocalDescriptor(*mut c_void);

impl Drop for LocalDescriptor {
    fn drop(&mut self) {
        // SAFETY: constructed only on successful acquisition of an owned
        // descriptor. No borrowed ACE, ACL or SID survives the descriptor.
        unsafe {
            windows_sys::Win32::Foundation::LocalFree(self.0);
        }
    }
}

impl LocalDescriptor {
    fn owner_only() -> io::Result<Self> {
        use windows_sys::Win32::Security::Authorization::{
            ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
        };
        // Protected DACL, allow file full access to OWNER RIGHTS only. Creation
        // applies it before any data is written instead of repairing it later.
        let policy: Vec<u16> = "D:P(A;;FA;;;OW)\0".encode_utf16().collect();
        let mut descriptor = std::ptr::null_mut();
        // SAFETY: the literal policy is NUL-terminated, and the writable out
        // parameter is adopted once, only on success. The size is optional.
        if unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                policy.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                std::ptr::null_mut(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(descriptor))
    }
}

// Fail closed on volumes that do not preserve protected access control.
fn verify_private(file: &File) -> io::Result<()> {
    use windows_sys::Win32::Security::{
        Authorization::{GetSecurityInfo, SE_FILE_OBJECT},
        GetAce, GetSecurityDescriptorControl, IsWellKnownSid, WinCreatorOwnerRightsSid,
        ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, DACL_SECURITY_INFORMATION, SE_DACL_PROTECTED, SID,
    };
    use windows_sys::Win32::Storage::FileSystem::FILE_ALL_ACCESS;
    let mut acl = std::ptr::null_mut();
    let mut raw = std::ptr::null_mut();
    // SAFETY: callers retain the handle for this synchronous call. Only the
    // DACL and owning descriptor are requested. Both out parameters are live.
    let error = unsafe {
        GetSecurityInfo(
            file.as_raw_handle(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut acl,
            std::ptr::null_mut(),
            &mut raw,
        )
    };
    if error != 0 {
        return Err(io::Error::from_raw_os_error(error as i32));
    }
    let descriptor = LocalDescriptor(raw);
    let mut control = 0;
    let mut revision = 0;
    let mut ace = std::ptr::null_mut();
    // SID includes space for the one subauthority of OWNER RIGHTS (S-1-3-4).
    const ALLOW_BYTES: usize =
        std::mem::offset_of!(ACCESS_ALLOWED_ACE, SidStart) + std::mem::size_of::<SID>();
    // SAFETY: the OS returned a validated, descriptor-owned ACL. Check the
    // pointer, one-entry count, GetAce result and ACE type before accessing
    // the allow mask and SID. The owner-rights SID has one subauthority.
    // The file security descriptor stays live throughout the checks.
    let private = unsafe {
        !descriptor.0.is_null()
            && !acl.is_null()
            && GetSecurityDescriptorControl(descriptor.0, &mut control, &mut revision) != 0
            && control & SE_DACL_PROTECTED != 0
            && usize::from((*acl).AclSize) >= std::mem::size_of::<ACL>() + ALLOW_BYTES
            && (*acl).AceCount == 1
            && GetAce(acl, 0, &mut ace) != 0 && !ace.is_null()
            && (*ace.cast::<ACE_HEADER>()).AceType == 0 // ACCESS_ALLOWED_ACE_TYPE
            && (*ace.cast::<ACE_HEADER>()).AceFlags == 0
            && usize::from((*ace.cast::<ACE_HEADER>()).AceSize) == ALLOW_BYTES
            && (*ace.cast::<ACCESS_ALLOWED_ACE>()).Mask == FILE_ALL_ACCESS
            && {
                let sid = std::ptr::addr_of_mut!((*ace.cast::<ACCESS_ALLOWED_ACE>()).SidStart).cast::<SID>();
                (*sid).SubAuthorityCount == 1
                    && IsWellKnownSid(sid.cast(), WinCreatorOwnerRightsSid) != 0
            }
    };
    if !private {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "private snapshot ACL unavailable",
        ));
    }
    Ok(())
}

/// A unique staging handle and its retained parent. On abort, mark only
/// this file for deletion. Never reopen an ambient path for cleanup.
pub(super) struct PrivateSnapshot {
    file: File,
    directory: File,
    committed: bool,
}

impl PrivateSnapshot {
    pub(super) fn new(parent: &std::path::Path) -> io::Result<Self> {
        let directory = Dir::open_ambient_dir(parent, ambient_authority())?.into_std_file();
        let name = format!(".kujo-snapshot-{}.tmp", uuid::Uuid::new_v4());
        let security = LocalDescriptor::owner_only()?;
        // GENERIC_WRITE | READ_CONTROL | DELETE | SYNCHRONIZE |
        // FILE_READ_ATTRIBUTES. FILE_CREATE never opens an existing file.
        let file = open_at_with_security(
            &directory,
            OsStr::new(&name),
            0x4013_0080,
            2,
            false,
            Some(&security),
        )?;
        let stage = Self { file, directory, committed: false };
        verify_private(&stage.file)?;
        Ok(stage)
    }

    pub(super) fn as_file_mut(&mut self) -> &mut File {
        &mut self.file
    }

    pub(super) fn publish(mut self, name: &OsStr) -> io::Result<()> {
        // The shared constructor supplies one validated sibling basename.
        if name.encode_wide().any(|c| c == 0 || c == b':' as u16) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid snapshot basename"));
        }
        publish(&self.file, &self.directory, name, Rename::Snapshot)?;
        self.committed = true;
        Ok(())
    }
}

impl Drop for PrivateSnapshot {
    fn drop(&mut self) {
        if !self.committed {
            let _ = discard(&self.file);
        }
    }
}

#[test]
fn nt_component_length_is_measured_in_bytes_and_never_truncated() {
    let units = vec![0xabcd; 32_768];
    assert_eq!(component_bytes(&units[..32_767]).unwrap(), 65_534);
    assert_eq!(component_bytes(&units).unwrap_err().kind(), io::ErrorKind::InvalidInput);
}

#[test]
fn concurrent_snapshots_retain_private_acl_after_every_round() {
    use std::io::{Read, Write};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("private.json");
    for round in 0u8..4 {
        let barrier = std::sync::Barrier::new(4);
        std::thread::scope(|scope| {
            for writer in 0u8..4 {
                let parent = root.path();
                let barrier = &barrier;
                scope.spawn(move || {
                    // Synchronize before fallible work so an I/O error cannot
                    // strand another writer behind the barrier.
                    barrier.wait();
                    let mut next = PrivateSnapshot::new(parent).unwrap();
                    next.as_file_mut().write_all(&[4 * round + writer; 1024]).unwrap();
                    next.publish(OsStr::new("private.json")).unwrap();
                });
            }
        });
        let mut published = File::open(&path).unwrap();
        verify_private(&published).expect("the published file must retain its protected DACL");
        let mut bytes = Vec::new();
        published.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes.len(), 1024);
        assert_eq!(bytes[0] / 4, round);
        assert!(bytes.iter().all(|&byte| byte == bytes[0]));
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    }
    root.close().unwrap();
}
