//! Native filesystem operations, independent of ArcForge's archive model and UI.

#[cfg(windows)]
#[allow(unsafe_code)]
#[path = "windows/filesystem.rs"]
mod windows;

#[cfg(windows)]
pub use windows::{
    FileIdentity, INPUT_METADATA_ACCESS, OpenedLink, PUBLICATION_ACCESS,
    READ_WITHOUT_WRITE_SHARING, REPLACEMENT_ACCESS, REPLACEMENT_SHARING, STAGED_ACCESS,
    SymbolicTarget, VolumeSpace, create_metadata_directory, create_stage_directory,
    current_user_sid, discard_open_file, file_attributes, file_change_time, file_inheritance,
    input_file_identity, make_private_directory, open_directory_security, open_for_removal,
    open_input_metadata, open_to_move, opened_link, owned_by_current_user, publish_open_file,
    remote_volume, remove_open_item, replace_open_file, volume_space,
};
