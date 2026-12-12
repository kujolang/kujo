// File: src/interpreter/native_functions/concurrency.rs
//
// Concurrency-related native functions (spawn, channels, etc.)

use crate::interpreter::{Interpreter, Value};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::{Arc, Mutex, MutexGuard};

pub const DEFAULT_CHANNEL_CAPACITY: usize = 256;

fn shared_value_store() -> &'static Mutex<HashMap<String, Value>> {
    static SHARED_VALUE_STORE: OnceLock<Mutex<HashMap<String, Value>>> = OnceLock::new();
    SHARED_VALUE_STORE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn lock_or_concurrency_error<'a, T>(
    mutex: &'a Mutex<T>,
    context: &str,
) -> Result<MutexGuard<'a, T>, Value> {
    mutex.lock().map_err(|_| Value::Error(format!("{}: shared state lock poisoned", context)))
}

pub fn handle(_interp: &mut Interpreter, name: &str, _arg_values: &[Value]) -> Option<Value> {
    let arg_values = _arg_values;
    let result = match name {
        "channel" => {
            // channel() - creates a new channel for thread communication
            if arg_values.len() != 0 {
                return Some(Value::Error(format!(
                    "channel() expects 0 arguments, got {}",
                    arg_values.len()
                )));
            }

            use std::sync::mpsc;
            let (sender, receiver) = mpsc::sync_channel(DEFAULT_CHANNEL_CAPACITY);
            #[allow(clippy::arc_with_non_send_sync)]
            let channel = Arc::new(Mutex::new((sender, receiver)));
            Value::Channel(channel)
        }
        "shared_set" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(
                    "shared_set requires (key, value) arguments".to_string(),
                ));
            }

            let key = match &arg_values[0] {
                Value::Str(s) => s.as_ref().clone(),
                _ => {
                    return Some(Value::Error("shared_set key must be a string".to_string()));
                }
            };

            let value = arg_values[1].clone();
            let mut store = match lock_or_concurrency_error(shared_value_store(), "shared_set") {
                Ok(guard) => guard,
                Err(error) => return Some(error),
            };
            let replaced = store.insert(key, value);
            drop(store);
            drop(replaced);
            Value::Bool(true)
        }
        "shared_get" => {
            if arg_values.len() != 1 {
                return Some(Value::Error("shared_get requires one key argument".to_string()));
            }

            let key = match &arg_values[0] {
                Value::Str(s) => s.as_str(),
                _ => {
                    return Some(Value::Error("shared_get key must be a string".to_string()));
                }
            };

            let store = match lock_or_concurrency_error(shared_value_store(), "shared_get") {
                Ok(guard) => guard,
                Err(error) => return Some(error),
            };
            if let Some(value) = store.get(key) {
                value.clone()
            } else {
                Value::Error(format!("shared_get key '{}' not found", key))
            }
        }
        "shared_has" => {
            if arg_values.len() != 1 {
                return Some(Value::Error("shared_has requires one key argument".to_string()));
            }

            let key = match &arg_values[0] {
                Value::Str(s) => s.as_str(),
                _ => {
                    return Some(Value::Error("shared_has key must be a string".to_string()));
                }
            };

            let store = match lock_or_concurrency_error(shared_value_store(), "shared_has") {
                Ok(guard) => guard,
                Err(error) => return Some(error),
            };
            Value::Bool(store.contains_key(key))
        }
        "shared_delete" => {
            if arg_values.len() != 1 {
                return Some(Value::Error("shared_delete requires one key argument".to_string()));
            }

            let key = match &arg_values[0] {
                Value::Str(s) => s.as_str(),
                _ => {
                    return Some(Value::Error("shared_delete key must be a string".to_string()));
                }
            };

            let mut store = match lock_or_concurrency_error(shared_value_store(), "shared_delete") {
                Ok(guard) => guard,
                Err(error) => return Some(error),
            };
            let removed = store.remove(key);
            drop(store);
            Value::Bool(removed.is_some())
        }
        "shared_add_int" => {
            if arg_values.len() != 2 {
                return Some(Value::Error(
                    "shared_add_int requires (key, delta) arguments".to_string(),
                ));
            }

            let key = match &arg_values[0] {
                Value::Str(s) => s.as_str(),
                _ => {
                    return Some(Value::Error("shared_add_int key must be a string".to_string()));
                }
            };

            let delta = match &arg_values[1] {
                Value::Int(n) => *n,
                _ => {
                    return Some(Value::Error("shared_add_int delta must be an int".to_string()));
                }
            };

            let mut store = match lock_or_concurrency_error(shared_value_store(), "shared_add_int")
            {
                Ok(guard) => guard,
                Err(error) => return Some(error),
            };
            if let Some(value) = store.get_mut(key) {
                match value {
                    Value::Int(current) => match current.checked_add(delta) {
                        Some(next) => {
                            *current = next;
                            Value::Int(next)
                        }
                        None => Value::Error("shared_add_int integer overflow".to_string()),
                    },
                    _ => Value::Error(format!(
                        "shared_add_int requires key '{}' to reference an int",
                        key
                    )),
                }
            } else {
                Value::Error(format!("shared_add_int key '{}' not found", key))
            }
        }

        _ => return None,
    };

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn cancellation_releases_a_full_channel_sender_without_enqueuing() {
        let channel = Arc::new(Mutex::new(mpsc::sync_channel(1)));
        channel.lock().unwrap().0.try_send(Value::Int(5)).unwrap();
        let flag = Arc::new(AtomicBool::new(false));
        let mut interpreter = Interpreter::new();
        interpreter.task_cancellation = Some(Arc::clone(&flag));
        let worker_channel = Arc::clone(&channel);
        let (entered, wait_entered) = mpsc::channel();
        let (done, wait_done) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            entered.send(()).unwrap();
            let result = interpreter.channel_send(&worker_channel, Value::Int(9));
            done.send(result).unwrap();
        });
        wait_entered.recv_timeout(Duration::from_secs(3)).unwrap();
        flag.store(true, Ordering::Release);
        let result = wait_done.recv_timeout(Duration::from_secs(3));
        let receiver = channel.lock().unwrap();
        assert!(matches!(receiver.1.try_recv(), Ok(Value::Int(5))));
        // On failure, draining the full channel still lets the worker exit.
        drop(receiver);
        worker.join().unwrap();
        assert!(matches!(result, Ok(Value::Error(message)) if message == "Task was cancelled"));
        assert!(matches!(channel.lock().unwrap().1.try_recv(), Err(mpsc::TryRecvError::Empty)));
    }
}
