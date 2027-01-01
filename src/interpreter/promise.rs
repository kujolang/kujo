//! A promise has one producer result and independently pollable waiters.
//!
//! The unpolled anchor retains completion even when a waiter times out or is
//! dropped. No receiver is replaced by a closed dummy channel during an await.
use super::Value;
use crate::benchmarks::profiler::runtime::{self as measurement, Metric};
use futures::future::Shared;
use futures::FutureExt;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};
#[cfg(not(target_family = "wasm"))]
use std::time::Duration;
use tokio::sync::oneshot::{self, error::TryRecvError};

type Receiver = oneshot::Receiver<Result<Value, String>>;
type Completion = Result<Result<Value, String>, oneshot::error::RecvError>;

pub struct PromiseReceiver {
    anchor: Shared<Receiver>,
    waiter: Option<Shared<Receiver>>,
}

impl From<Receiver> for PromiseReceiver {
    fn from(receiver: Receiver) -> Self {
        Self { anchor: receiver.shared(), waiter: None }
    }
}

impl Clone for PromiseReceiver {
    fn clone(&self) -> Self {
        Self { anchor: self.anchor.clone(), waiter: None }
    }
}

impl Future for PromiseReceiver {
    type Output = Completion;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        measurement::add(Metric::PromisePolls, 1);
        let this = self.get_mut();
        if let Some(result) = this.anchor.peek() {
            measurement::add(Metric::PromiseReady, 1);
            return Poll::Ready(result.clone());
        }
        let waiter = this.waiter.get_or_insert_with(|| this.anchor.clone());
        let result = Pin::new(waiter).poll(cx);
        measurement::add(
            if result.is_ready() { Metric::PromiseReady } else { Metric::PromisePending },
            1,
        );
        if result.is_ready() {
            this.waiter = None;
        }
        result
    }
}

impl PromiseReceiver {
    // Cancellation belongs to this waiter, not the shared producer result.
    #[cfg(not(target_family = "wasm"))]
    pub(crate) async fn wait(mut self, cancellation: Option<&AtomicBool>) -> Option<Completion> {
        let Some(cancellation) = cancellation else {
            return Some(self.await);
        };
        loop {
            if cancellation.load(Ordering::Acquire) {
                return None;
            }
            tokio::select! {
                result = &mut self => return Some(result),
                _ = tokio::time::sleep(Duration::from_millis(2)) => {}
            }
        }
    }

    /// No other thread can complete a promise here, so waiting would never end.
    #[cfg(target_family = "wasm")]
    pub(crate) async fn wait(mut self, _cancellation: Option<&AtomicBool>) -> Option<Completion> {
        if matches!(self.try_recv(), Err(TryRecvError::Empty)) {
            return Some(Ok(Err("Waiting for a pending promise is unavailable on wasm32".into())));
        }
        Some(self.await)
    }

    pub fn try_recv(&mut self) -> Result<Result<Value, String>, TryRecvError> {
        // Cooperative VM dispatch polls periodically. A temporary waiter avoids
        // replacing the wakers registered by other tasks on this same promise.
        let mut waiter = self.clone();
        let mut context = Context::from_waker(futures::task::noop_waker_ref());
        match Pin::new(&mut waiter).poll(&mut context) {
            Poll::Ready(Ok(value)) => Ok(value),
            Poll::Ready(Err(_)) => Err(TryRecvError::Closed),
            Poll::Pending => Err(TryRecvError::Empty),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelling_a_pending_waiter_preserves_the_shared_result() {
        super::super::AsyncRuntime::block_on(async {
            let (sender, receiver) = oneshot::channel();
            let receiver = PromiseReceiver::from(receiver);
            let cancelled = AtomicBool::new(false);
            let waiting = receiver.clone().wait(Some(&cancelled));
            tokio::pin!(waiting);
            assert!(futures::poll!(waiting.as_mut()).is_pending());
            cancelled.store(true, Ordering::Release);
            assert!(waiting.await.is_none());

            sender.send(Ok(Value::Int(42))).unwrap();
            assert!(matches!(receiver.await, Ok(Ok(Value::Int(42)))));
        });
    }
}
