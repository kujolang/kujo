//! Opt-in process lifetime ownership for externally supervised Windows runtimes.
//! This does not grant capabilities or sandbox filesystem/network access.

#[cfg(not(windows))]
pub fn own_descendants() -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "--kill-children-on-exit is supported only on Windows",
    ))
}

#[cfg(windows)]
pub fn own_descendants() -> std::io::Result<()> {
    use win_custody::{Job, JobLimits};

    // Successful admission retains this non-inheritable job until the OS closes
    // our handles on exit. Children inherit job membership only.
    Job::create(&JobLimits::new().kill_on_close(true))?.assign_current_process()
}
