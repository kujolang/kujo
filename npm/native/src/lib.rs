//! One owner per Node environment. Only strings and integer handles cross Node-API.
use kujo::embedding::{Session, VERSION};
use napi::{Error, Result};
use napi_derive::napi;
use std::{
    cell::RefCell,
    panic::{catch_unwind, AssertUnwindSafe},
    path::Path,
};

#[napi]
pub fn runtime_version() -> &'static str {
    VERSION
}

#[napi]
pub struct Bridge(RefCell<Option<Session>>);

fn guarded<T>(f: impl FnOnce() -> std::result::Result<T, String>) -> Result<T> {
    catch_unwind(AssertUnwindSafe(f))
        .map_err(|_| Error::from_reason("KUJO_RUNTIME: internal embedding failure"))?
        .map_err(Error::from_reason)
}

impl Bridge {
    fn with_session<T>(
        &self,
        f: impl FnOnce(&mut Session) -> std::result::Result<T, String>,
    ) -> Result<T> {
        let mut slot = self
            .0
            .try_borrow_mut()
            .map_err(|_| Error::from_reason("KUJO_RUNTIME: reentrant call"))?;
        guarded(|| {
            let mut session = slot.take().ok_or("KUJO_RUNTIME: session closed")?;
            let result = f(&mut session);
            *slot = Some(session);
            result
        })
    }
}

#[napi]
impl Bridge {
    #[napi(constructor)]
    pub fn new(root: String) -> Result<Self> {
        guarded(|| Session::new(Path::new(&root)).map(|s| Self(RefCell::new(Some(s)))))
    }
    #[napi]
    pub fn inspect(&self, path: String) -> Result<String> {
        self.with_session(|s| s.inspect(Path::new(&path)).map(|m| m.to_string()))
    }
    #[napi]
    pub fn instantiate(&self, path: String, digest: String) -> Result<u32> {
        self.with_session(|s| s.instantiate(Path::new(&path), &digest).map(|i| i as u32))
    }
    #[napi]
    pub fn call(&self, id: u32, name: String, args: String) -> Result<String> {
        self.with_session(|s| {
            let args =
                serde_json::from_str(&args).map_err(|_| "KUJO_CONVERSION: malformed arguments")?;
            s.call(id as usize, &name, args).map(|v| v.to_string())
        })
    }
}
