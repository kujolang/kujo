//! Opt-in local cache for trusted source execution. The directory must be
//! dedicated to Kujo. A digest detects corruption, not malicious same-user code.
pub(super) mod codec;
mod verify;

#[cfg(unix)]
pub(super) use unix::Cache;
#[cfg(unix)]
mod unix;
