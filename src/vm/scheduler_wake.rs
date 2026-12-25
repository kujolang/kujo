//! Wake an idle cooperative round as soon as any awaited promise settles.
use super::{OpCode, Value, VM};
use std::future::Future;
use std::pin::Pin;
use std::sync::{mpsc, Arc};
use std::task::{Context, Wake, Waker};
use std::time::Duration;

struct Notify(mpsc::SyncSender<()>);

impl Wake for Notify {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        // A single queued notification is sufficient for the entire round.
        let _ = self.0.try_send(());
    }
}

fn wait_any<F: Future>(mut waiters: Vec<F>, budget: Duration) -> bool
where
    F: Unpin,
{
    let (tx, rx) = mpsc::sync_channel(1);
    let wake = Waker::from(Arc::new(Notify(tx)));
    let mut cx = Context::from_waker(&wake);
    for waiter in &mut waiters {
        if Pin::new(waiter).poll(&mut cx).is_ready() {
            return true;
        }
    }
    // Keep every registered waiter alive until notification or timeout.
    rx.recv_timeout(budget).is_ok()
}

impl VM {
    pub(super) fn wait_for_scheduler_progress(&self, budget: Duration) {
        let mut waiters = Vec::with_capacity(self.execution_contexts.len());
        for snapshot in self.execution_contexts.values() {
            if !matches!(snapshot.chunk.instructions.get(snapshot.ip), Some(OpCode::Await)) {
                return;
            }
            let Some(Value::Promise { receiver, .. }) = snapshot.stack.last() else {
                return;
            };
            // The clone has its own registration on the shared result.
            // Never wait with a receiver locked or consume the VM's result.
            waiters.push(receiver.lock().unwrap().clone());
        }
        wait_any(waiters, budget.min(Duration::from_millis(1)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::FutureExt;
    use tokio::sync::oneshot;

    #[test]
    fn notification_survives_another_observer_and_a_dropped_producer() {
        let (_pending, first) = oneshot::channel::<i64>();
        let (tx, second) = oneshot::channel();
        let second = second.shared();
        let observer = second.clone();
        tx.send(42).unwrap();
        assert!(wait_any(vec![first.shared(), second], Duration::ZERO));
        assert_eq!(observer.now_or_never(), Some(Ok(42)));
        let (tx, closed) = oneshot::channel::<i64>();
        drop(tx);
        assert!(wait_any(vec![closed], Duration::ZERO));
    }

    #[test]
    fn notifications_are_coalesced_even_when_sent_before_waiting() {
        let (tx, rx) = mpsc::sync_channel(1);
        let wake = Arc::new(Notify(tx));
        wake.wake_by_ref();
        wake.wake_by_ref();
        assert_eq!(rx.try_recv(), Ok(()));
        assert_eq!(rx.try_recv(), Err(mpsc::TryRecvError::Empty));
        let (_tx, pending) = oneshot::channel::<i64>();
        assert!(!wait_any(vec![pending], Duration::ZERO));
    }
}
