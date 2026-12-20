//! Optional, per-connection dispatch. A worker never owns a pool or lease.
use super::{AsyncRuntime, DatabaseHandle, RuntimeSafePostgresClient};
use postgres::types::ToSql;
use std::sync::{mpsc, Arc};
use std::thread;

type Job = Box<dyn FnOnce() + Send>;
const MAX_SQL_BYTES: usize = 64 * 1024;

pub(super) struct Worker {
    sender: Option<mpsc::SyncSender<Job>>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    pub(super) fn start() -> Result<Arc<Self>, String> {
        let (tx, rx) = mpsc::sync_channel::<Job>(0);
        let thread = thread::Builder::new()
            .name("kujo-pg".into())
            .spawn(move || {
                while let Ok(job) = rx.recv() {
                    job();
                }
            })
            .map_err(|_| "could not start PostgreSQL worker".to_string())?;
        Ok(Arc::new(Self { sender: Some(tx), thread: Some(thread) }))
    }

    fn run<T: Send + 'static>(
        &self,
        job: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, String> {
        let (tx, rx) = mpsc::sync_channel(1);
        let stopped = || "PostgreSQL worker stopped".to_string();
        self.sender
            .as_ref()
            .ok_or_else(stopped)?
            .send(Box::new(move || {
                let _ = tx.send(job());
            }))
            .map_err(|_| stopped())?;
        // Never resubmit a failed handoff. The server may have committed.
        rx.recv().map_err(|_| stopped())
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        drop(self.sender.take());
        if let Some(thread) = self.thread.take() {
            if thread.thread().id() != thread::current().id() {
                let _ = thread.join();
            }
        }
    }
}

impl RuntimeSafePostgresClient {
    pub(crate) fn dispatch<T: Send + 'static>(
        handle: Arc<DatabaseHandle<Self>>,
        operation: impl FnOnce(&mut Self) -> T + Send + 'static,
    ) -> Result<T, String> {
        let lock_error = |e: super::super::database_handle::DatabaseHandleError| {
            e.message("PostgreSQL client lock poisoned")
        };
        let worker = handle.lock().map_err(lock_error)?.worker.clone();
        // The handle can be detached between submission and execution. Lock
        // the original slot again on the worker, never the next borrower's.
        let job = move || {
            let mut client = handle.lock().map_err(lock_error)?;
            Ok(operation(&mut client))
        };
        match worker {
            Some(worker) => worker.run(job)?,
            None => AsyncRuntime::run_runtime_safe_blocking(job),
        }
    }

    fn statement(
        &mut self,
        sql: &Arc<String>,
        count: usize,
    ) -> Result<Option<postgres::Statement>, postgres::Error> {
        if !self.reuse || count == 0 || sql.len() > MAX_SQL_BYTES {
            self.statement = None;
            return Ok(None);
        }
        if let Some((key, statement)) = &self.statement {
            if key == sql {
                return Ok(Some(statement.clone()));
            }
        }
        self.statement = None;
        let prepared = self.prepare(sql.as_str())?;
        self.statement = Some((Arc::clone(sql), prepared.clone()));
        Ok(Some(prepared))
    }

    pub(crate) fn run_sql<T>(
        &mut self,
        sql: &Arc<String>,
        params: &[&(dyn ToSql + Sync)],
        call: impl FnOnce(
            &mut postgres::Client,
            &dyn postgres::ToStatement,
            &[&(dyn ToSql + Sync)],
        ) -> Result<T, postgres::Error>,
    ) -> Result<T, postgres::Error> {
        let statement = self.statement(sql, params.len())?;
        let client = self.client.as_mut().expect("open PostgreSQL client");
        let result = match statement {
            Some(ref prepared) => call(client, prepared, params),
            None => call(client, sql.as_ref(), params),
        };
        if result.is_err() {
            self.statement = None;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn database_worker_reuses_thread_and_joins_on_close() {
        let worker = Worker::start().unwrap();
        let first = worker.run(|| thread::current().id()).unwrap();
        assert_ne!(first, thread::current().id());
        assert_eq!(first, worker.run(|| thread::current().id()).unwrap());
        drop(worker);
    }

    #[test]
    fn database_worker_does_not_replay_after_failure() {
        let worker = Worker::start().unwrap();
        assert!(worker.run(|| panic!("test worker failure")).is_err());
        assert!(worker.run(|| 1).is_err());
    }
}
