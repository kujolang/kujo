//! One outstanding regular-file write. The outer BufWriter fills the next
//! block while the kernel accepts the previous one. No worker owns a path.
use std::io::{self, Write};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

pub(super) struct WriteBehind {
    requests: Option<Sender<Vec<u8>>>,
    completed: Receiver<io::Result<Vec<u8>>>,
    worker: Option<JoinHandle<()>>,
    spare: Option<Vec<u8>>,
}

impl WriteBehind {
    pub(super) fn start(mut sink: impl Write + Send + 'static) -> io::Result<Self> {
        let (requests, blocks) = mpsc::channel::<Vec<u8>>();
        let (done, completed) = mpsc::channel();
        let worker = thread::Builder::new().name("search-output".into()).spawn(move || {
            for mut block in blocks {
                if let Err(error) = sink.write_all(&block) {
                    let _ = done.send(Err(error));
                    break;
                }
                block.clear();
                if done.send(Ok(block)).is_err() {
                    break;
                }
            }
        })?;
        Ok(Self {
            requests: Some(requests),
            completed,
            worker: Some(worker),
            spare: Some(Vec::new()),
        })
    }

    pub(super) fn drain(&mut self) -> io::Result<()> {
        if self.spare.is_none() {
            self.spare = Some(self.completed.recv().map_err(|_| Self::stopped())??);
        }
        Ok(())
    }

    fn stopped() -> io::Error {
        io::Error::other("search output worker stopped")
    }

    pub(super) fn submit(&mut self, bytes: &[u8]) -> io::Result<()> {
        // The single buffer is the credit for the next send. An error
        // consumes it permanently, preventing retry after a partial write.
        self.drain()?;
        let mut block = self.spare.take().unwrap();
        block.extend_from_slice(bytes);
        self.requests.as_ref().unwrap().send(block).map_err(|_| Self::stopped())
    }
}

impl Drop for WriteBehind {
    fn drop(&mut self) {
        self.requests.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Short(Sender<Vec<u8>>, usize);
    impl Write for Short {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.1 == 0 {
                return Err(io::Error::from(io::ErrorKind::StorageFull));
            }
            let n = bytes.len().min(3).min(self.1);
            self.1 -= n;
            self.0.send(bytes[..n].to_vec()).unwrap();
            Ok(n)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn short_writes_drain_in_order_and_drop_joins() {
        let (tx, rx) = mpsc::channel();
        let mut out = WriteBehind::start(Short(tx, 100)).unwrap();
        out.submit(b"abcde").unwrap();
        out.submit(b"fg").unwrap();
        out.drain().unwrap();
        assert_eq!(rx.try_iter().flatten().collect::<Vec<_>>(), b"abcdefg");
        out.submit(b"end").unwrap();
        drop(out);
        assert_eq!(rx.try_iter().flatten().collect::<Vec<_>>(), b"end");
        assert!(matches!(rx.try_recv(), Err(mpsc::TryRecvError::Disconnected)));
    }

    #[test]
    fn failed_block_is_never_replayed() {
        let (tx, rx) = mpsc::channel();
        let mut out = WriteBehind::start(Short(tx, 4)).unwrap();
        out.submit(b"abcdef").unwrap();
        assert_eq!(out.drain().unwrap_err().kind(), io::ErrorKind::StorageFull);
        assert!(out.submit(b"next").is_err());
        drop(out);
        assert_eq!(rx.try_iter().flatten().collect::<Vec<_>>(), b"abcd");
    }
}
