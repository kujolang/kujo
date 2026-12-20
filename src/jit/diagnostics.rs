//! Opt-in, numeric-only lifecycle diagnostics for the external profiler.
//! Snapshot runs are isolated children with private pipes on stdin/stderr.
//! No clock, I/O or environment access on ordinary worker invocations.
use std::time::Instant;

#[derive(Clone, Copy)]
pub(super) enum Mode {
    Off,
    Record,
    Snapshot,
}

impl Mode {
    pub(super) fn from_env() -> Self {
        match std::env::var("KUJO_JIT_DIAGNOSTICS").as_deref() {
            Ok("record") => Self::Record,
            Ok("snapshot") => Self::Snapshot,
            _ => Self::Off,
        }
    }

    #[inline]
    pub(super) fn start(self) -> Option<Instant> {
        (!matches!(self, Self::Off)).then(Instant::now)
    }

    #[inline]
    pub(super) fn mark(self, phase: &'static str, start: Option<Instant>) -> Option<Instant> {
        start.map(|t| self.report(phase, t))
    }

    #[cold]
    fn report(self, phase: &str, started: Instant) -> Instant {
        let ns = started.elapsed().as_nanos();
        eprintln!("KUJO_JIT_PHASE {phase} {ns}");
        if matches!(self, Self::Snapshot) {
            // One byte per checkpoint. EOF or a closed observer never changes
            // the compiled program's result. No guest input is used as code.
            let _ = std::io::Read::read_exact(&mut std::io::stdin().lock(), &mut [0]);
        }
        Instant::now()
    }
}
