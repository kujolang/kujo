//! Per-command Windows ownership, independent of the optional runtime-wide job.

use process_wrap::std::resume_process;
use std::{
    io,
    os::windows::{io::AsHandle, process::CommandExt},
    process::{Child, Command},
};
use win_custody::{Job, JobLimits};
use windows_sys::Win32::System::Threading::CREATE_SUSPENDED;

pub(crate) struct CommandJob(Job);

impl CommandJob {
    pub(crate) fn spawn(command: &mut Command) -> io::Result<(Child, Self)> {
        let job = Job::create(&JobLimits::new().kill_on_close(true))?;
        // Suspend before admission so no application code runs outside the
        // job. Resume by the owned process handle, with no PID/thread lookup.
        let mut child = command.creation_flags(CREATE_SUSPENDED).spawn()?;
        if let Err(error) = job.assign(&child).and_then(|()| resume_process(child.as_handle())) {
            // Reap the suspended child even if it never entered the job.
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::other(format!("cannot own process descendants: {error}")));
        }
        Ok((child, Self(job)))
    }

    pub(crate) fn terminate(&self) -> io::Result<()> {
        self.0.terminate(1)
    }
}
