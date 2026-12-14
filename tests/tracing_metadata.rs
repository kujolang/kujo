use std::sync::Mutex;
use tracing::span::{Attributes, Id, Record};
use tracing::subscriber::Interest;
use tracing::{Event, Metadata, Subscriber};

struct Events<'a>(&'a Mutex<Vec<&'static Metadata<'static>>>);

impl Subscriber for Events<'_> {
    fn register_callsite(&self, metadata: &'static Metadata<'static>) -> Interest {
        if self.enabled(metadata) {
            Interest::always()
        } else {
            Interest::never()
        }
    }

    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.target() == "kujo::metadata_test"
    }

    fn event(&self, event: &Event<'_>) {
        self.0.lock().unwrap().push(event.metadata());
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn enter(&self, _: &Id) {}
    fn exit(&self, _: &Id) {}
}

#[test]
fn concurrent_event_dispatch_preserves_callsite_identity_and_metadata() {
    fn record(value: u32) {
        tracing::info!(name: "probe", target: "kujo::metadata_test", value);
    }

    // Different dispatchers must still observe the same static callsite.
    static SEEN: Mutex<Vec<&'static Metadata<'static>>> = Mutex::new(Vec::new());
    let start = std::sync::Barrier::new(8);
    std::thread::scope(|scope| {
        for i in 0..8 {
            let start = &start;
            scope.spawn(move || {
                tracing::subscriber::with_default(Events(&SEEN), || {
                    start.wait();
                    record(i);
                });
            });
        }
    });

    let seen = SEEN.lock().unwrap();
    assert_eq!(seen.len(), 8);
    let first = seen[0];
    assert!(seen.iter().all(|metadata| std::ptr::eq(*metadata, first)));
    assert_eq!(first.name(), "probe");
    assert_eq!(first.target(), "kujo::metadata_test");
    assert!(first.is_event());
    assert!(first.fields().field("value").is_some());
    assert!(first.file().unwrap().ends_with("tracing_metadata.rs"));
    assert!(first.line().is_some());
}
