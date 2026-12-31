// The callback runs on its owning VM/interpreter thread. No queue or extra
// reader runs ahead of it. Keep the raw text only for the public result and
// cassette contract, with the same total byte limit as buffered requests.
use super::*;
use std::io::BufRead;
use std::time::Instant;

const MAX_FRAME: usize = 1024 * 1024;
const MAX_EVENTS: usize = 65_536;

type Callback<'a> = dyn FnMut(&str, &Value) -> Result<bool, Value> + 'a;

pub(super) struct Delivery<'a> {
    invoke: &'a mut Callback<'a>,
    start: Instant,
    timeout: Duration,
    pub(super) error: Option<Value>,
}

impl<'a> Delivery<'a> {
    pub(super) fn new(invoke: &'a mut Callback<'a>, timeout: Duration) -> Self {
        Self { invoke, start: Instant::now(), timeout, error: None }
    }

    fn check_time(&self) -> Result<(), String> {
        if self.start.elapsed() >= self.timeout {
            return Err("ai_stream_chat live delivery timeout".into());
        }
        Ok(())
    }

    fn deliver(&mut self, event: &Value) -> Result<(), String> {
        for (delta, raw) in extract_stream_callback_chunks(event) {
            self.check_time()?;
            match (self.invoke)(&delta, &raw) {
                Ok(true) => self.check_time()?,
                Ok(false) => return Err("ai_stream_chat live delivery cancelled".into()),
                Err(error) => {
                    self.error = Some(error);
                    return Err("ai_stream_chat live callback failed".into());
                }
            }
        }
        Ok(())
    }

    pub(super) fn read(
        &mut self,
        input: impl Read,
        headers: &DictMap,
    ) -> Result<(String, Value), String> {
        let mime = headers.get("content-type").or_else(|| headers.get("Content-Type"));
        if !matches!(mime,Some(Value::Str(v)) if v.split(';').next().is_some_and(|s| s.trim().eq_ignore_ascii_case("text/event-stream")))
        {
            return Err("ai_stream_chat live_sse requires text/event-stream".into());
        }
        let mut reader = io::BufReader::with_capacity(HTTP_RESPONSE_STREAM_CHUNK_BYTES, input);
        let mut body = Vec::new();
        let mut stream = Events::default();
        let mut boundary = 0;
        loop {
            self.check_time()?;
            let before = body.len();
            let remaining = (MAX_FRAME - (before - boundary))
                .min(network_policy::MAX_NETWORK_BODY_BYTES - before);
            let n = reader
                .by_ref()
                .take((remaining + 1) as u64)
                .read_until(b'\n', &mut body)
                .map_err(|_| "ai_stream_chat live response read failed")?;
            self.check_time()?;
            if n == 0 {
                break;
            }
            if n > remaining {
                return Err("ai_stream_chat live response exceeds frame or body limit".into());
            }
            let line =
                std::str::from_utf8(&body[before..]).map_err(|_| "invalid live SSE UTF-8")?;
            let Some(line) = line.strip_suffix('\n') else {
                return Err("truncated live SSE line".into());
            };
            let line = line.trim_end_matches('\r');
            if line.is_empty() {
                boundary = body.len();
            }
            stream.line(line, Some(self))?;
        }
        if !stream.done || !stream.data.is_empty() {
            return Err("incomplete live SSE stream".into());
        }
        let text = String::from_utf8(body).map_err(|_| "invalid live SSE UTF-8")?;
        Ok((text, stream.finish()))
    }
}

// One event parser for legacy buffered responses, live responses and replay.
// Buffered decoding retains its historical end-of-file flush and permissive
// framing. Live delivery accepts only complete data events and a DONE marker.
#[derive(Default)]
struct Events {
    choices: Vec<Value>,
    usage: Option<Value>,
    data: Vec<String>,
    count: usize,
    done: bool,
}

impl Events {
    fn line(&mut self, line: &str, live: Option<&mut Delivery<'_>>) -> Result<(), String> {
        if let Some(data) = line.strip_prefix("data:") {
            if self.done {
                return Err("unexpected data after live SSE completion".into());
            }
            if live.is_some() && self.data.len() >= MAX_EVENTS {
                return Err("live SSE data line limit".into());
            }
            self.data.push(data.trim_start().to_string());
        }
        if !line.is_empty() || self.data.is_empty() {
            return Ok(());
        }
        let data = self.data.join("\n");
        self.data.clear();
        if data.trim() == "[DONE]" {
            self.done = true;
            return Ok(());
        }
        self.count += 1;
        if live.is_some() && self.count > MAX_EVENTS {
            return Err("live SSE event limit".into());
        }
        let event = builtins::parse_json(data.trim()).map_err(|e| {
            if live.is_some() {
                "invalid live SSE JSON".to_string()
            } else {
                format!("event-stream JSON decode error: {}", e)
            }
        })?;
        let Value::Dict(fields) = &event else {
            return if live.is_some() { Err("invalid live SSE event".into()) } else { Ok(()) };
        };
        if let Some(delivery) = live {
            if fields.contains_key("error")
                || !matches!(fields.get("choices"), Some(Value::Array(_)) | None)
                || (!fields.contains_key("choices") && !fields.contains_key("usage"))
            {
                return Err("invalid live SSE event".into());
            }
            if let Some(Value::Array(choices)) = fields.get("choices") {
                if choices.len() > MAX_EVENTS - self.choices.len()
                    || choices.iter().any(|v| !matches!(v, Value::Dict(_)))
                {
                    return Err("invalid live SSE choices".into());
                }
            }
            delivery.deliver(&event)?;
        }
        if let Some(Value::Array(choices)) = fields.get("choices") {
            self.choices.extend(choices.iter().cloned());
        }
        if let Some(usage) = fields.get("usage") {
            self.usage = Some(usage.clone());
        }
        Ok(())
    }

    fn finish(self) -> Value {
        let mut root = DictMap::default();
        root.insert("choices".into(), Value::Array(Arc::new(self.choices)));
        if let Some(usage) = self.usage {
            root.insert("usage".into(), usage);
        }
        Value::Dict(Arc::new(root))
    }
}

pub(super) fn buffered(body: &str) -> Result<Value, String> {
    let mut events = Events::default();
    for line in body.lines() {
        events.line(line.trim_end_matches('\r'), None)?;
        if events.done {
            break;
        }
    }
    events.line("", None)?;
    Ok(events.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers() -> DictMap {
        let mut h = DictMap::default();
        h.insert(
            "content-type".into(),
            Value::Str(Arc::new("text/event-stream; charset=utf-8".into())),
        );
        h
    }

    #[test]
    fn parity_with_buffered_choices_and_trailing_usage() {
        let text=concat!(
            ": ping\r\nid: 8\r\ndata: {\"choices\":[\r\ndata: {\"delta\":{\"content\":\"é\"}}]}\r\n\r\n",
            "id: 8\ndata: {\"choices\":[{\"delta\":{\"content\":\"b\"},\"finish_reason\":\"stop\"}]}\n\n",
            "data: {\"choices\":[],\"usage\":{\"total_tokens\":2}}\n\ndata: [DONE]\n\n"
        );
        let mut seen = Vec::new();
        let mut push = |delta: &str, _: &Value| {
            seen.push(delta.to_string());
            Ok(true)
        };
        let (raw, parsed) = Delivery::new(&mut push, Duration::from_secs(5))
            .read(text.as_bytes(), &headers())
            .unwrap();
        assert_eq!(raw, text);
        assert_eq!(seen, ["é", "b"]);
        assert_eq!(
            builtins::to_json(&parsed).unwrap(),
            builtins::to_json(&buffered(text).unwrap()).unwrap()
        );
    }

    #[test]
    fn incomplete_or_invalid_input_never_completes() {
        let oversized = "x".repeat(MAX_FRAME + 1);
        for body in [
            "data: {}\n\n",
            "data: {\"choices\":[]}\n\n",
            "data: [DONE]\n",
            "data: bad\n\ndata: [DONE]\n\n",
            "data: [DONE]\n\ndata: {}\n\n",
            &oversized,
        ] {
            let mut ok = |_: &str, _: &Value| Ok(true);
            assert!(Delivery::new(&mut ok, Duration::from_secs(5))
                .read(body.as_bytes(), &headers())
                .is_err());
        }
    }

    #[test]
    fn callback_can_cancel_inside_coalesced_choices() {
        let body = b"data: {\"choices\":[{\"text\":\"a\"},{\"text\":\"b\"}]}\n\ndata: [DONE]\n\n";
        let mut called = 0;
        let mut stop = |_: &str, _: &Value| {
            called += 1;
            Ok(false)
        };
        let result = Delivery::new(&mut stop, Duration::from_secs(5)).read(&body[..], &headers());
        assert!(matches!(result,Err(message) if message.contains("cancelled")));
        assert_eq!(called, 1);
    }
}
