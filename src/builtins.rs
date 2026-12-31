// File: src/builtins.rs
//
// Built-in native functions for the Kujo standard library.
// These are implemented in Rust for performance and provide
// core functionality for math, strings, arrays, I/O operations, and JSON.

use crate::interpreter::{DictMap, Value};
#[cfg(feature = "runtime-network")]
use crate::network_policy;
use crate::runtime_limits;
use base64::{engine::general_purpose, Engine as _};
use jsonwebtoken::{
    decode_with_provider, encode_with_provider, Algorithm, DecodingKey, EncodingKey, Header,
    Validation,
};

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use regex::Regex;
use serde::{Deserialize, Serialize};
#[cfg(feature = "runtime-network")]
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::collections::HashMap;
use std::env;
use std::fs;
#[cfg(feature = "runtime-network")]
use std::fs::{File, OpenOptions};
#[cfg(feature = "runtime-network")]
use std::io::{Read, Write};
#[cfg(unix)]
#[cfg(feature = "runtime-network")]
use std::os::unix::fs::OpenOptionsExt;
#[cfg(all(unix, test))]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use time::{Date, OffsetDateTime, UtcDateTime};
use uuid::Uuid;

pub(crate) mod json_count;
mod json_decode;
pub(crate) use json_decode::short_integers;
mod json_serialize;
mod jwt_crypto;

/// The CLI runs one program per process. Worker threads and imported modules
/// must observe the same immutable choice. Embedders retain the 1.x defaults.
pub(crate) static TYPED_BUILTINS: OnceLock<()> = OnceLock::new();

pub(crate) fn typed_builtins() -> bool {
    TYPED_BUILTINS.get().is_some()
}

pub(crate) fn membership_result(present: bool) -> Value {
    if typed_builtins() {
        Value::Bool(present)
    } else {
        Value::Int(i64::from(present))
    }
}

/// Global seeded RNG for deterministic testing
/// When set, all random functions use this instead of thread_rng()
static SEEDED_RNG: Mutex<Option<StdRng>> = Mutex::new(None);

fn lock_seeded_rng() -> std::sync::MutexGuard<'static, Option<StdRng>> {
    SEEDED_RNG.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub(crate) fn math_constants() -> [(String, Value); 2] {
    [
        ("PI".to_string(), Value::Float(std::f64::consts::PI)),
        ("E".to_string(), Value::Float(std::f64::consts::E)),
    ]
}

/// Return the math constants for callers that need a standalone map.
pub fn get_builtins() -> HashMap<String, Value> {
    HashMap::from(math_constants())
}

/// Math functions
pub fn abs(x: f64) -> f64 {
    x.abs()
}

pub fn sqrt(x: f64) -> f64 {
    x.sqrt()
}

pub fn pow(base: f64, exp: f64) -> f64 {
    base.powf(exp)
}

pub fn floor(x: f64) -> f64 {
    x.floor()
}

pub fn ceil(x: f64) -> f64 {
    x.ceil()
}

pub fn round(x: f64) -> f64 {
    x.round()
}

pub fn min(a: f64, b: f64) -> f64 {
    a.min(b)
}

pub fn max(a: f64, b: f64) -> f64 {
    a.max(b)
}

pub fn sin(x: f64) -> f64 {
    x.sin()
}

pub fn cos(x: f64) -> f64 {
    x.cos()
}

pub fn tan(x: f64) -> f64 {
    x.tan()
}

pub fn log(x: f64) -> f64 {
    x.ln()
}

pub fn exp(x: f64) -> f64 {
    x.exp()
}

/// Random number functions
/// Set a seed for deterministic random number generation (for testing)
pub fn set_random_seed(seed: u64) {
    let rng = StdRng::seed_from_u64(seed);
    *lock_seeded_rng() = Some(rng);
}

/// Clear the random seed, returning to true randomness
pub fn clear_random_seed() {
    *lock_seeded_rng() = None;
}

/// Generate a random float between 0.0 and 1.0
pub fn random() -> f64 {
    let mut seeded = lock_seeded_rng();
    if let Some(ref mut rng) = *seeded {
        rng.gen::<f64>()
    } else {
        drop(seeded); // Release lock before using thread_rng
        let mut rng = rand::thread_rng();
        rng.gen::<f64>()
    }
}

/// Generate a random integer between min and max (inclusive)
pub fn random_int(min: f64, max: f64) -> f64 {
    let min_i = min as i64;
    let max_i = max as i64;

    let mut seeded = lock_seeded_rng();
    if let Some(ref mut rng) = *seeded {
        rng.gen_range(min_i..=max_i) as f64
    } else {
        drop(seeded); // Release lock before using thread_rng
        let mut rng = rand::thread_rng();
        rng.gen_range(min_i..=max_i) as f64
    }
}

/// Select a random element from an array
pub fn random_choice(arr: &[Value]) -> Value {
    if arr.is_empty() {
        return Value::Int(0);
    }

    let mut seeded = lock_seeded_rng();
    let idx = if let Some(ref mut rng) = *seeded {
        rng.gen_range(0..arr.len())
    } else {
        drop(seeded); // Release lock before using thread_rng
        let mut rng = rand::thread_rng();
        rng.gen_range(0..arr.len())
    };

    arr[idx].clone()
}

/// Generate a RFC 4122 version 4 UUID string.
pub fn uuid_v4() -> String {
    Uuid::new_v4().to_string()
}

/// Generate a random lowercase alphanumeric identifier.
pub fn random_id(length: usize) -> String {
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";

    let make_char = |idx: usize| ALPHABET[idx] as char;
    let mut seeded = lock_seeded_rng();

    if let Some(ref mut rng) = *seeded {
        (0..length).map(|_| make_char(rng.gen_range(0..ALPHABET.len()))).collect()
    } else {
        drop(seeded);
        let mut rng = rand::thread_rng();
        (0..length).map(|_| make_char(rng.gen_range(0..ALPHABET.len()))).collect()
    }
}

/// Array generation functions
/// Generate a range of numbers
/// range(stop) - generate [0, 1, 2, ..., stop-1]
/// range(start, stop) - generate [start, start+1, ..., stop-1]
/// range(start, stop, step) - generate [start, start+step, start+2*step, ..., <stop]
pub fn range(args: &[Value]) -> Result<Vec<Value>, String> {
    fn value_to_i64(value: &Value) -> Result<i64, String> {
        match value {
            Value::Int(n) => Ok(*n),
            Value::Float(f) if f.is_finite() => Ok(*f as i64),
            Value::Float(_) => Err("range() requires finite numeric arguments".to_string()),
            _ => Err("range() requires numeric arguments".to_string()),
        }
    }

    fn checked_range_len(start: i64, stop: i64, step: i64) -> Result<usize, String> {
        if step == 0 {
            return Err("range() step cannot be zero".to_string());
        }

        if (step > 0 && start >= stop) || (step < 0 && start <= stop) {
            return Ok(0);
        }

        let distance = if step > 0 {
            (stop as i128) - (start as i128)
        } else {
            (start as i128) - (stop as i128)
        };
        let step_abs = (step as i128).abs();
        let len = ((distance - 1) / step_abs) + 1;
        let max = runtime_limits::MAX_GENERATED_SEQUENCE_ITEMS as i128;
        if len > max {
            return Err(format!(
                "range() would generate {} items, exceeding maximum generated sequence length {}",
                len,
                runtime_limits::MAX_GENERATED_SEQUENCE_ITEMS
            ));
        }

        Ok(len as usize)
    }

    fn build_range(start: i64, stop: i64, step: i64) -> Result<Vec<Value>, String> {
        let len = checked_range_len(start, stop, step)?;
        let mut result = Vec::with_capacity(len);
        let mut current = start;
        for index in 0..len {
            result.push(Value::Int(current));
            if index + 1 < len {
                current = current.checked_add(step).ok_or_else(|| {
                    "range() overflowed while generating sequence values".to_string()
                })?;
            }
        }
        Ok(result)
    }

    match args.len() {
        1 => {
            // range(stop)
            let stop = value_to_i64(&args[0])?;
            build_range(0, stop, 1)
        }
        2 => {
            // range(start, stop)
            let start = value_to_i64(&args[0])?;
            let stop = value_to_i64(&args[1])?;
            build_range(start, stop, 1)
        }
        3 => {
            // range(start, stop, step)
            let start = value_to_i64(&args[0])?;
            let stop = value_to_i64(&args[1])?;
            let step = value_to_i64(&args[2])?;
            build_range(start, stop, step)
        }
        _ => Err("range() requires 1, 2, or 3 arguments".to_string()),
    }
}

/// String functions
// Public library compatibility API; the CLI uses cached string-access helpers.
#[allow(dead_code)]
pub fn str_len(s: &str) -> f64 {
    s.chars().count() as f64
}

// Public library compatibility API; the CLI uses cached string-access helpers.
#[allow(dead_code)]
pub fn substring(s: &str, start: f64, end: f64) -> String {
    let start_idx = start as usize;
    let end_idx = end as usize;
    let chars: Vec<char> = s.chars().collect();

    if start_idx >= chars.len() {
        return String::new();
    }

    let end_idx = end_idx.min(chars.len());
    chars[start_idx..end_idx].iter().collect()
}

pub fn to_upper(s: &str) -> String {
    s.to_uppercase()
}

pub fn to_lower(s: &str) -> String {
    s.to_lowercase()
}

pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
    }
}

#[allow(dead_code)] // Public library API.
pub fn trim(s: &str) -> String {
    s.trim().to_string()
}

#[allow(dead_code)] // Public library API.
pub fn trim_start(s: &str) -> String {
    s.trim_start().to_string()
}

#[allow(dead_code)] // Public library API.
pub fn trim_end(s: &str) -> String {
    s.trim_end().to_string()
}

pub fn contains(s: &str, substr: &str) -> bool {
    s.contains(substr)
}

pub fn replace(s: &str, old: &str, new: &str) -> String {
    s.replace(old, new)
}

pub fn starts_with(s: &str, prefix: &str) -> bool {
    s.starts_with(prefix)
}

pub fn ends_with(s: &str, suffix: &str) -> bool {
    s.ends_with(suffix)
}

pub fn index_of(s: &str, substr: &str) -> f64 {
    match s.find(substr) {
        Some(idx) => s[..idx].chars().count() as f64,
        None => -1.0,
    }
}

#[allow(dead_code)] // Public library API.
pub fn repeat(s: &str, count: f64) -> String {
    let count = count as usize;
    s.repeat(count)
}

#[allow(dead_code)] // Public library API
pub fn char_at(s: &str, index: f64) -> String {
    let idx = index as usize;
    s.chars().nth(idx).map(|c| c.to_string()).unwrap_or_default()
}

pub fn is_empty(s: &str) -> bool {
    s.is_empty()
}

// Public library compatibility API; the CLI uses cached string-access helpers.
#[allow(dead_code)]
pub fn count_chars(s: &str) -> i64 {
    s.chars().count() as i64
}

// Public compatibility API. The runtime collects directly into Values.
#[allow(dead_code)]
pub fn split(s: &str, delimiter: &str) -> Vec<String> {
    s.split(delimiter).map(|s| s.to_string()).collect()
}

// Public library compatibility API. The runtime joins its Values directly.
#[allow(dead_code)]
pub fn join(arr: &[String], separator: &str) -> String {
    arr.join(separator)
}

/// Pad on the left to the requested Unicode-scalar width.
#[allow(dead_code)] // Public library API.
pub fn str_pad_left(s: &str, width: i64, pad_char: &str) -> String {
    pad_text(s, (width as usize).saturating_sub(s.chars().count()), pad_char, true)
}

/// Pad on the right to the requested Unicode-scalar width.
#[allow(dead_code)] // Public library API.
pub fn str_pad_right(s: &str, width: i64, pad_char: &str) -> String {
    pad_text(s, (width as usize).saturating_sub(s.chars().count()), pad_char, false)
}

pub(crate) fn pad_text(s: &str, count: usize, pad_char: &str, left: bool) -> String {
    if count == 0 {
        return s.to_owned();
    }
    let padding = pad_char.chars().next().unwrap_or(' ').to_string().repeat(count);
    if left {
        format!("{padding}{s}")
    } else {
        format!("{s}{padding}")
    }
}

/// Split on LF or CRLF, preserving lone carriage returns.
pub fn str_lines(s: &str) -> Vec<String> {
    s.lines().map(|line| line.to_string()).collect()
}

/// Split on Unicode whitespace.
pub fn str_words(s: &str) -> Vec<String> {
    s.split_whitespace().map(|word| word.to_string()).collect()
}

/// Reverse a string
pub fn str_reverse(s: &str) -> String {
    s.chars().rev().collect()
}

/// Convert string to URL-friendly slug
pub fn str_slugify(s: &str) -> String {
    // Lowercase the whole string so contextual Unicode mappings are preserved.
    let lowercase = s.to_lowercase();
    let mut result = String::new();
    let mut pending_separators = 0usize;
    for c in lowercase.chars() {
        if c.is_alphanumeric() {
            if pending_separators > 0 {
                // Match non-overlapping replacements of "--" with "-".
                result.extend(std::iter::repeat_n('-', pending_separators.div_ceil(2)));
                pending_separators = 0;
            }
            result.push(c);
        } else if (c.is_whitespace() || c == '_') && !result.is_empty() {
            pending_separators += 1;
        }
    }
    result
}

/// Truncate string to specified length with optional suffix
#[allow(dead_code)] // Public library API
pub fn str_truncate(s: &str, max_len: i64, suffix: &str) -> String {
    truncate_text(s, max_len as usize, suffix).into_owned()
}

pub(crate) fn truncate_text<'a>(s: &'a str, max_len: usize, suffix: &str) -> Cow<'a, str> {
    if s.len() <= max_len || s.chars().nth(max_len).is_none() {
        return Cow::Borrowed(s);
    }

    let keep = max_len.saturating_sub(suffix.chars().count());
    let mut chars = s.chars();
    if keep > 0 {
        chars.nth(keep - 1);
    }
    let prefix = &s[..s.len() - chars.as_str().len()];
    let mut result = String::with_capacity(prefix.len() + suffix.len());
    result.push_str(prefix);
    result.push_str(suffix);
    Cow::Owned(result)
}

/// Convert string to camelCase
pub fn str_to_camel_case(s: &str) -> String {
    let words: Vec<&str> =
        s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();

    if words.is_empty() {
        return String::new();
    }

    let mut result = words[0].to_lowercase();
    for word in &words[1..] {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            result.push_str(&first.to_uppercase().to_string());
            result.push_str(&chars.as_str().to_lowercase());
        }
    }

    result
}

/// Convert string to snake_case
pub fn str_to_snake_case(s: &str) -> String {
    let mut result = String::new();
    let mut prev_was_upper = false;

    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 && !prev_was_upper {
                result.push('_');
            }
            result.push(c.to_lowercase().next().unwrap());
            prev_was_upper = true;
        } else if c.is_alphanumeric() {
            result.push(c);
            prev_was_upper = false;
        } else if !c.is_whitespace() && c != '_' && c != '-' {
            // Skip non-alphanumeric characters except underscore and hyphen
            prev_was_upper = false;
        } else {
            if i > 0 && !result.ends_with('_') {
                result.push('_');
            }
            prev_was_upper = false;
        }
    }

    result.trim_matches('_').to_string()
}

/// Convert string to kebab-case
pub fn str_to_kebab_case(s: &str) -> String {
    str_to_snake_case(s).replace('_', "-")
}

/// String formatting function
/// Format a string with sprintf-style placeholders
/// Supports: %s (string), %d (integer), %f (float)
pub fn format_string(template: &str, args: &[Value]) -> Result<String, String> {
    let mut result = String::new();
    let mut arg_index = 0;
    let mut chars = template.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '%' {
            if let Some(&next_ch) = chars.peek() {
                if next_ch == '%' {
                    // Escaped %%
                    result.push('%');
                    chars.next();
                } else if next_ch == 's' || next_ch == 'd' || next_ch == 'f' {
                    chars.next();

                    if arg_index >= args.len() {
                        return Err(format!(
                            "format() missing argument for placeholder %{}",
                            next_ch
                        ));
                    }

                    let formatted = match next_ch {
                        's' => {
                            // %s - string
                            match &args[arg_index] {
                                Value::Str(s) => s.as_ref().clone(),
                                Value::Int(n) => n.to_string(),
                                Value::Float(f) => f.to_string(),
                                Value::Bool(b) => b.to_string(),
                                Value::Null => "null".to_string(),
                                Value::Array(_) => "[Array]".to_string(),
                                Value::Dict(_) => "{Dict}".to_string(),
                                _ => format!("{:?}", args[arg_index]),
                            }
                        }
                        'd' => {
                            // %d - integer
                            match &args[arg_index] {
                                Value::Int(n) => n.to_string(),
                                Value::Float(f) => (*f as i64).to_string(),
                                Value::Bool(b) => if *b { "1" } else { "0" }.to_string(),
                                _ => {
                                    return Err(format!(
                                        "format() %d requires numeric argument, got {:?}",
                                        args[arg_index]
                                    ))
                                }
                            }
                        }
                        'f' => {
                            // %f - float
                            match &args[arg_index] {
                                Value::Float(f) => f.to_string(),
                                Value::Int(n) => (*n as f64).to_string(),
                                _ => {
                                    return Err(format!(
                                        "format() %f requires numeric argument, got {:?}",
                                        args[arg_index]
                                    ))
                                }
                            }
                        }
                        _ => unreachable!(),
                    };

                    result.push_str(&formatted);
                    arg_index += 1;
                } else {
                    result.push(ch);
                }
            } else {
                result.push(ch);
            }
        } else {
            result.push(ch);
        }
    }

    Ok(result)
}

/// JSON functions
pub(crate) const MAX_JSON_INPUT_BYTES: usize = runtime_limits::MAX_FILE_IO_BYTES;
const MAX_JSON_NESTING_DEPTH: usize = 64;

/// Parse a JSON string into a Kujo value
/// Infrastructure for json.parse() builtin
#[allow(dead_code)]
pub fn parse_json(json_str: &str) -> Result<Value, String> {
    if json_str.len() > MAX_JSON_INPUT_BYTES {
        return Err(format!(
            "JSON input exceeds maximum input size of {} bytes",
            MAX_JSON_INPUT_BYTES
        ));
    }

    if let Some(value) = json_decode::decode(json_str) {
        return Ok(value);
    }

    match serde_json::from_str::<serde_json::Value>(json_str) {
        Ok(json_value) => {
            validate_json_nesting_depth(&json_value)?;
            Ok(json_to_kujo_value(json_value))
        }
        Err(e) => Err(format!("JSON parse error: {}", e)),
    }
}

/// Convert a Kujo value to a JSON string
/// Infrastructure for json.stringify() builtin
#[allow(dead_code)]
pub fn to_json(value: &Value) -> Result<String, String> {
    json_serialize::encode(value, false)
}

/// Convert a Kujo value to a pretty-printed JSON string
#[allow(dead_code)]
pub fn to_json_pretty(value: &Value) -> Result<String, String> {
    json_serialize::encode(value, true)
}

/// Convert serde_json::Value to Kujo Value
pub(crate) fn json_to_kujo_value(json: serde_json::Value) -> Value {
    match json {
        serde_json::Value::Null => Value::Null, // null -> Null
        serde_json::Value::Bool(b) => Value::Bool(b),
        serde_json::Value::Number(n) => {
            // Preserve integer vs float distinction
            if let Some(i) = n.as_i64() {
                Value::Int(i)
            } else if let Some(u) = n.as_u64() {
                if let Ok(i) = i64::try_from(u) {
                    Value::Int(i)
                } else {
                    Value::Float(u as f64)
                }
            } else if let Some(f) = n.as_f64() {
                Value::Float(f)
            } else {
                Value::Null
            }
        }
        serde_json::Value::String(s) => Value::Str(Arc::new(s)),
        serde_json::Value::Array(arr) => {
            let kujo_arr: Vec<Value> = arr.into_iter().map(json_to_kujo_value).collect();
            Value::Array(Arc::new(kujo_arr))
        }
        serde_json::Value::Object(obj) => {
            let mut kujo_dict = DictMap::default();
            for (key, val) in obj {
                kujo_dict.insert(key.into(), json_to_kujo_value(val));
            }
            Value::Dict(Arc::new(kujo_dict))
        }
    }
}

/// Convert Kujo Value to serde_json::Value
pub(crate) fn kujo_value_to_json(value: &Value) -> Result<serde_json::Value, String> {
    kujo_value_to_json_with_depth(value, 0)
}

fn kujo_value_to_json_with_depth(value: &Value, depth: usize) -> Result<serde_json::Value, String> {
    if depth > MAX_JSON_NESTING_DEPTH {
        return Err(format!(
            "JSON value exceeds maximum nesting depth of {}",
            MAX_JSON_NESTING_DEPTH
        ));
    }

    match value {
        Value::Null => Ok(serde_json::Value::Null),
        Value::Int(n) => Ok(serde_json::Value::Number(serde_json::Number::from(*n))),
        Value::Float(n) => {
            if !n.is_finite() {
                return Err(format!("Cannot convert non-finite float {} to JSON", n));
            }

            let number = serde_json::Number::from_f64(*n)
                .ok_or_else(|| format!("Cannot convert non-finite float {} to JSON", n))?;
            Ok(serde_json::Value::Number(number))
        }
        Value::Str(s) => Ok(serde_json::Value::String(s.as_ref().clone())),
        Value::Secret(_) => Ok(serde_json::Value::String("***".to_string())),
        Value::Bool(b) => Ok(serde_json::Value::Bool(*b)),
        Value::Array(arr) => {
            let mut json_arr = Vec::new();
            for item in arr.iter() {
                json_arr.push(kujo_value_to_json_with_depth(item, depth + 1)?);
            }
            Ok(serde_json::Value::Array(json_arr))
        }
        Value::Dict(dict) => {
            let mut json_obj = serde_json::Map::new();
            let mut entries: Vec<(&Arc<str>, &Value)> = dict.iter().collect();
            entries.sort_by(|(left, _), (right, _)| left.as_ref().cmp(right.as_ref()));
            for (key, val) in entries {
                json_obj.insert(key.to_string(), kujo_value_to_json_with_depth(val, depth + 1)?);
            }
            Ok(serde_json::Value::Object(json_obj))
        }
        Value::FixedDict { keys, values } => {
            let mut json_obj = serde_json::Map::new();
            for (key, val) in keys.iter().zip(values.iter()) {
                json_obj.insert(key.to_string(), kujo_value_to_json_with_depth(val, depth + 1)?);
            }
            Ok(serde_json::Value::Object(json_obj))
        }
        Value::IntDict(dict) => {
            let mut json_obj = serde_json::Map::new();
            let mut entries: Vec<(&i64, &Value)> = dict.iter().collect();
            entries.sort_by_key(|(key, _)| **key);
            for (key, val) in entries {
                json_obj.insert(key.to_string(), kujo_value_to_json_with_depth(val, depth + 1)?);
            }
            Ok(serde_json::Value::Object(json_obj))
        }
        Value::DenseIntDict(values) => {
            let mut json_obj = serde_json::Map::new();
            for (index, val) in values.iter().enumerate() {
                json_obj.insert(index.to_string(), kujo_value_to_json_with_depth(val, depth + 1)?);
            }
            Ok(serde_json::Value::Object(json_obj))
        }
        Value::DenseIntDictInt(_) | Value::DenseIntDictIntFull(_) => {
            let dictionary = value.integer_dictionary_as_dict().expect("integer dictionary");
            kujo_value_to_json_with_depth(&dictionary, depth)
        }
        _ => Err(format!("Cannot convert {:?} to JSON", value)),
    }
}

pub(crate) fn validate_json_nesting_depth(root: &serde_json::Value) -> Result<(), String> {
    if !json_fits_depth(root, MAX_JSON_NESTING_DEPTH) {
        return Err(format!(
            "JSON input exceeds maximum nesting depth of {MAX_JSON_NESTING_DEPTH}"
        ));
    }
    Ok(())
}

// Keep one frame per level. A wide array of scalars needs no recursive calls
// or temporary list of pending values.
fn json_fits_depth(value: &serde_json::Value, remaining: usize) -> bool {
    use serde_json::Value as Json;

    fn children_fit<'a>(
        mut children: impl ExactSizeIterator<Item = &'a Json>,
        remaining: usize,
    ) -> bool {
        if remaining == 0 {
            return children.len() == 0;
        }
        children.all(|child| match child {
            Json::Array(_) | Json::Object(_) => json_fits_depth(child, remaining - 1),
            _ => true,
        })
    }

    match value {
        Json::Array(items) => children_fit(items.iter(), remaining),
        Json::Object(entries) => children_fit(entries.values(), remaining),
        _ => true,
    }
}

/// TOML functions
/// Parse a TOML string into a Kujo value
/// Infrastructure for toml.parse() builtin
#[allow(dead_code)]
pub fn parse_toml(toml_str: &str) -> Result<Value, String> {
    match toml::from_str::<toml::Value>(toml_str) {
        Ok(toml_value) => Ok(toml_to_kujo_value(toml_value)),
        Err(e) if toml_str.len() > 512 => {
            let location = e
                .span()
                .map(|span| format!(" at bytes {}..{}", span.start, span.end))
                .unwrap_or_default();
            Err(format!(
                "TOML parse error{location}: {}",
                crate::errors::diagnostic_input_preview(e.message())
            ))
        }
        Err(e) => Err(format!("TOML parse error: {}", e)),
    }
}

/// Convert a Kujo value to a TOML string
/// Infrastructure for toml.stringify() builtin
#[allow(dead_code)]
pub fn to_toml(value: &Value) -> Result<String, String> {
    let toml_value = kujo_value_to_toml(value)?;
    match toml::to_string(&toml_value) {
        Ok(s) => Ok(s),
        Err(e) => Err(format!("TOML serialization error: {}", e)),
    }
}

/// Convert toml::Value to Kujo Value
#[allow(dead_code)]
fn toml_to_kujo_value(toml: toml::Value) -> Value {
    match toml {
        toml::Value::String(s) => Value::Str(Arc::new(s)),
        toml::Value::Integer(i) => Value::Int(i),
        toml::Value::Float(f) => Value::Float(f),
        toml::Value::Boolean(b) => Value::Bool(b),
        toml::Value::Datetime(dt) => Value::Str(Arc::new(dt.to_string())),
        toml::Value::Array(arr) => {
            let kujo_arr: Vec<Value> = arr.into_iter().map(toml_to_kujo_value).collect();
            Value::Array(Arc::new(kujo_arr))
        }
        toml::Value::Table(table) => {
            let mut kujo_dict = DictMap::default();
            for (key, val) in table {
                kujo_dict.insert(key.into(), toml_to_kujo_value(val));
            }
            Value::Dict(Arc::new(kujo_dict))
        }
    }
}

/// Convert Kujo Value to toml::Value
#[allow(dead_code)]
fn kujo_value_to_toml(value: &Value) -> Result<toml::Value, String> {
    match value {
        Value::Null => Ok(toml::Value::String(String::new())), // TOML doesn't have null, use empty string
        Value::Int(n) => Ok(toml::Value::Integer(*n)),
        Value::Float(n) => Ok(toml::Value::Float(*n)),
        Value::Str(s) => Ok(toml::Value::String(s.as_ref().clone())),
        Value::Secret(_) => Ok(toml::Value::String("***".to_string())),
        Value::Bool(b) => Ok(toml::Value::Boolean(*b)),
        Value::Array(arr) => {
            let mut toml_arr = Vec::new();
            for item in arr.iter() {
                toml_arr.push(kujo_value_to_toml(item)?);
            }
            Ok(toml::Value::Array(toml_arr))
        }
        Value::Dict(dict) => {
            let mut toml_table = toml::map::Map::new();
            for (key, val) in dict.iter() {
                toml_table.insert(key.to_string(), kujo_value_to_toml(val)?);
            }
            Ok(toml::Value::Table(toml_table))
        }
        Value::FixedDict { keys, values } => {
            let mut toml_table = toml::map::Map::new();
            for (key, val) in keys.iter().zip(values.iter()) {
                toml_table.insert(key.to_string(), kujo_value_to_toml(val)?);
            }
            Ok(toml::Value::Table(toml_table))
        }
        Value::IntDict(dict) => {
            let mut toml_table = toml::map::Map::new();
            for (key, val) in dict.iter() {
                toml_table.insert(key.to_string(), kujo_value_to_toml(val)?);
            }
            Ok(toml::Value::Table(toml_table))
        }
        Value::DenseIntDict(values) => {
            let mut toml_table = toml::map::Map::new();
            for (index, val) in values.iter().enumerate() {
                toml_table.insert(index.to_string(), kujo_value_to_toml(val)?);
            }
            Ok(toml::Value::Table(toml_table))
        }
        Value::DenseIntDictInt(_) | Value::DenseIntDictIntFull(_) => {
            let dictionary = value.integer_dictionary_as_dict().expect("integer dictionary");
            kujo_value_to_toml(&dictionary)
        }
        _ => Err(format!("Cannot convert {:?} to TOML", value)),
    }
}

/// YAML functions
/// Parse a YAML string into a Kujo value
/// Infrastructure for yaml.parse() builtin
#[allow(dead_code)]
pub fn parse_yaml(yaml_str: &str) -> Result<Value, String> {
    match serde_yaml::from_str::<serde_yaml::Value>(yaml_str) {
        Ok(yaml_value) => Ok(yaml_to_kujo_value(yaml_value)),
        Err(e) => Err(format!("YAML parse error: {}", e)),
    }
}

/// Convert a Kujo value to a YAML string
/// Infrastructure for yaml.stringify() builtin
#[allow(dead_code)]
pub fn to_yaml(value: &Value) -> Result<String, String> {
    let yaml_value = kujo_value_to_yaml(value)?;
    match serde_yaml::to_string(&yaml_value) {
        Ok(s) => Ok(s),
        Err(e) => Err(format!("YAML serialization error: {}", e)),
    }
}

/// Convert serde_yaml::Value to Kujo Value
#[allow(dead_code)]
fn yaml_to_kujo_value(yaml: serde_yaml::Value) -> Value {
    match yaml {
        serde_yaml::Value::Null => Value::Null,
        serde_yaml::Value::Bool(b) => Value::Bool(b),
        serde_yaml::Value::Number(n) => {
            // Preserve integer vs float distinction
            if let Some(i) = n.as_i64() {
                Value::Int(i)
            } else if let Some(f) = n.as_f64() {
                Value::Float(f)
            } else {
                Value::Int(0)
            }
        }
        serde_yaml::Value::String(s) => Value::Str(Arc::new(s)),
        serde_yaml::Value::Sequence(arr) => {
            let kujo_arr: Vec<Value> = arr.into_iter().map(yaml_to_kujo_value).collect();
            Value::Array(Arc::new(kujo_arr))
        }
        serde_yaml::Value::Mapping(map) => {
            let mut kujo_dict = DictMap::default();
            for (key, val) in map {
                if let serde_yaml::Value::String(key_str) = key {
                    kujo_dict.insert(key_str.into(), yaml_to_kujo_value(val));
                } else {
                    // Convert non-string keys to strings
                    let key_str = format!("{:?}", key);
                    kujo_dict.insert(key_str.into(), yaml_to_kujo_value(val));
                }
            }
            Value::Dict(Arc::new(kujo_dict))
        }
        serde_yaml::Value::Tagged(tagged) => {
            // Handle tagged values by converting the value itself
            yaml_to_kujo_value(tagged.value)
        }
    }
}

/// Convert Kujo Value to serde_yaml::Value
#[allow(dead_code)]
fn kujo_value_to_yaml(value: &Value) -> Result<serde_yaml::Value, String> {
    match value {
        Value::Null => Ok(serde_yaml::Value::Null),
        Value::Int(n) => Ok(serde_yaml::Value::Number((*n).into())),
        Value::Float(n) => Ok(serde_yaml::Value::Number(serde_yaml::Number::from(*n))),
        Value::Str(s) => Ok(serde_yaml::Value::String(s.as_ref().clone())),
        Value::Secret(_) => Ok(serde_yaml::Value::String("***".to_string())),
        Value::Bool(b) => Ok(serde_yaml::Value::Bool(*b)),
        Value::Array(arr) => {
            let mut yaml_arr = Vec::new();
            for item in arr.iter() {
                yaml_arr.push(kujo_value_to_yaml(item)?);
            }
            Ok(serde_yaml::Value::Sequence(yaml_arr))
        }
        Value::Dict(dict) => {
            let mut yaml_map = serde_yaml::Mapping::new();
            for (key, val) in dict.iter() {
                yaml_map
                    .insert(serde_yaml::Value::String(key.to_string()), kujo_value_to_yaml(val)?);
            }
            Ok(serde_yaml::Value::Mapping(yaml_map))
        }
        Value::FixedDict { keys, values } => {
            let mut yaml_map = serde_yaml::Mapping::new();
            for (key, val) in keys.iter().zip(values.iter()) {
                yaml_map
                    .insert(serde_yaml::Value::String(key.to_string()), kujo_value_to_yaml(val)?);
            }
            Ok(serde_yaml::Value::Mapping(yaml_map))
        }
        Value::IntDict(dict) => {
            let mut yaml_map = serde_yaml::Mapping::new();
            for (key, val) in dict.iter() {
                yaml_map
                    .insert(serde_yaml::Value::String(key.to_string()), kujo_value_to_yaml(val)?);
            }
            Ok(serde_yaml::Value::Mapping(yaml_map))
        }
        Value::DenseIntDict(values) => {
            let mut yaml_map = serde_yaml::Mapping::new();
            for (index, val) in values.iter().enumerate() {
                yaml_map
                    .insert(serde_yaml::Value::String(index.to_string()), kujo_value_to_yaml(val)?);
            }
            Ok(serde_yaml::Value::Mapping(yaml_map))
        }
        Value::DenseIntDictInt(_) | Value::DenseIntDictIntFull(_) => {
            let dictionary = value.integer_dictionary_as_dict().expect("integer dictionary");
            kujo_value_to_yaml(&dictionary)
        }
        _ => Err(format!("Cannot convert {:?} to YAML", value)),
    }
}

/// Headerless CSV records with positional, lossless string fields.
pub fn parse_csv_rows(text: &str) -> Result<Value, String> {
    use crate::runtime_limits::{MAX_FILE_IO_BYTES, MAX_GENERATED_SEQUENCE_ITEMS};
    if text.len() > MAX_FILE_IO_BYTES {
        return Err(format!("CSV input exceeds {MAX_FILE_IO_BYTES} bytes"));
    }
    // csv::Reader intentionally tolerates malformed quotes. This API rejects
    // those rather than silently repairing records before returning them.
    #[derive(Clone, Copy)]
    enum State {
        Start,
        Plain,
        Quoted,
        Closed,
    }
    let mut state = State::Start;
    // csv::Reader treats the leading UTF-8 signature as part of the encoding.
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    let signature_bytes = text.len() - body.len();
    for (offset, byte) in body.bytes().enumerate() {
        let offset = offset + signature_bytes;
        state = match (state, byte) {
            (State::Start, b'"') => State::Quoted,
            (State::Quoted, b'"') => State::Closed,
            (State::Quoted, _) => State::Quoted,
            (State::Closed, b'"') => State::Quoted,
            (_, b',' | b'\n' | b'\r') => State::Start,
            (State::Plain, b'"') | (State::Closed, _) => {
                return Err(format!("CSV invalid quoting at byte {offset}"))
            }
            _ => State::Plain,
        };
    }
    if matches!(state, State::Quoted) {
        return Err("CSV unterminated quoted field".into());
    }
    let mut reader = csv::ReaderBuilder::new().has_headers(false).from_reader(text.as_bytes());
    let mut rows = Vec::new();
    let mut fields = 0;
    let mut record = csv::StringRecord::new();
    while reader.read_record(&mut record).map_err(|error| format!("CSV record error: {error}"))? {
        fields += record.len();
        if fields > MAX_GENERATED_SEQUENCE_ITEMS {
            return Err(format!("CSV exceeds {MAX_GENERATED_SEQUENCE_ITEMS} fields"));
        }
        rows.push(Value::Array(Arc::new(
            record.iter().map(|field| Value::Str(Arc::new(field.to_string()))).collect(),
        )));
    }
    Ok(Value::Array(Arc::new(rows)))
}

/// CSV functions
/// Parse a CSV string into a Kujo array of dictionaries
/// Each row becomes a dictionary with column headers as keys
/// Infrastructure for csv.parse() builtin
#[allow(dead_code)]
pub fn parse_csv(csv_str: &str) -> Result<Value, String> {
    let mut reader = csv::Reader::from_reader(csv_str.as_bytes());

    // Get headers
    let headers = reader.headers().map_err(|e| format!("CSV header error: {e}"))?;
    let mut seen_headers = std::collections::HashSet::new();
    if headers.iter().any(|header| !seen_headers.insert(header)) {
        return Err("CSV header error: duplicate column names are not representable".to_string());
    }
    let headers: Vec<Arc<str>> = headers.iter().map(Arc::from).collect();

    let mut rows = Vec::new();
    let mut record = csv::StringRecord::new();
    while reader.read_record(&mut record).map_err(|error| format!("CSV parse error: {error}"))? {
        let mut row_dict = DictMap::with_capacity_and_hasher(headers.len(), Default::default());
        for (header, field) in headers.iter().zip(record.iter()) {
            let value = if let Ok(num) = field.parse::<i64>() {
                Value::Int(num)
            } else if let Ok(num) = field.parse::<f64>() {
                Value::Float(num)
            } else {
                Value::Str(Arc::new(field.to_string()))
            };
            row_dict.insert(Arc::clone(header), value);
        }
        rows.push(Value::Dict(Arc::new(row_dict)));
    }

    Ok(Value::Array(Arc::new(rows)))
}

/// Convert a Kujo array of dictionaries to a CSV string
/// Infrastructure for csv.stringify() builtin
#[allow(dead_code)]
pub fn to_csv(value: &Value) -> Result<String, String> {
    let Value::Array(rows) = value else {
        return Err("CSV requires array of dictionaries".to_string());
    };
    let Some(first) = rows.first() else {
        return Err("CSV requires non-empty array".to_string());
    };
    let first = csv_row_fields(first)?;
    let headers: Vec<&str> = first.keys().copied().collect();
    let mut writer = csv::Writer::from_writer(vec![]);
    writer.write_record(&headers).map_err(|e| format!("CSV write error: {e}"))?;
    let column_offsets: HashMap<_, _> =
        headers.iter().enumerate().map(|(index, header)| (*header, index)).collect();
    let mut cells = vec![None; headers.len()];
    let mut record = CsvOutputRecord::default();
    for row in rows.iter() {
        cells.fill(None);
        match row {
            Value::Dict(fields) => place_csv_cells(fields.iter(), &column_offsets, &mut cells)?,
            Value::FixedDict { keys, values } => {
                place_csv_cells(keys.iter().zip(values.iter()), &column_offsets, &mut cells)?;
            }
            _ => return Err("CSV requires array of dictionaries".to_string()),
        }
        record.fill(cells.iter().copied())?;
        writer.write_record(&record.fields).map_err(|e| format!("CSV write error: {e}"))?;
    }
    let bytes = writer.into_inner().map_err(|e| format!("CSV write error: {e}"))?;
    String::from_utf8(bytes).map_err(|e| format!("CSV encoding error: {e}"))
}

fn place_csv_cells<'a>(
    fields: impl Iterator<Item = (&'a Arc<str>, &'a Value)>,
    column_offsets: &HashMap<&str, usize>,
    cells: &mut [Option<&'a Value>],
) -> Result<(), String> {
    for (key, value) in fields {
        let Some(&index) = column_offsets.get(key.as_ref()) else {
            return Err("CSV row contains a column absent from the first row".to_string());
        };
        cells[index] = Some(value);
    }
    Ok(())
}

#[derive(Default)]
struct CsvOutputRecord {
    fields: csv::StringRecord,
    scratch: String,
}

impl CsvOutputRecord {
    fn fill<'a>(&mut self, values: impl Iterator<Item = Option<&'a Value>>) -> Result<(), String> {
        use std::fmt::Write as _;
        self.fields.clear();
        for value in values {
            self.scratch.clear();
            let cell: &str = match value {
                Some(Value::Int(n)) => {
                    write!(self.scratch, "{n}").expect("formatting to String cannot fail");
                    &self.scratch
                }
                Some(Value::Float(n)) => {
                    write!(self.scratch, "{n}").expect("formatting to String cannot fail");
                    &self.scratch
                }
                Some(Value::Str(s)) => s.as_str(),
                Some(Value::Secret(_)) => "***",
                Some(Value::Bool(true)) => "true",
                Some(Value::Bool(false)) => "false",
                Some(Value::Null) | None => "",
                _ => return Err("CSV cells must be scalar values".to_string()),
            };
            self.fields.push_field(cell);
        }
        Ok(())
    }
}

// Establish the schema in lexical order using borrowed first-row keys.
fn csv_row_fields(value: &Value) -> Result<std::collections::BTreeMap<&str, &Value>, String> {
    match value {
        Value::Dict(fields) => Ok(fields.iter().map(|(k, v)| (k.as_ref(), v)).collect()),
        Value::FixedDict { keys, values } => {
            Ok(keys.iter().zip(values.iter()).map(|(k, v)| (k.as_ref(), v)).collect())
        }
        _ => Err("CSV requires array of dictionaries".to_string()),
    }
}

/// Date/Time functions
/// Get current Unix timestamp (seconds since epoch)
pub fn now() -> f64 {
    timestamp_seconds(jiff::Timestamp::now())
}

fn timestamp_seconds(timestamp: jiff::Timestamp) -> f64 {
    timestamp.as_duration().as_secs_f64()
}

/// Get current UTC time as an ISO-8601 UTC timestamp.
pub fn now_utc() -> String {
    jiff::Timestamp::now().strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn safe_duration_since_unix_epoch(now: SystemTime) -> Duration {
    now.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO)
}

/// Get current Unix timestamp in seconds.
pub fn now_unix() -> i64 {
    safe_duration_since_unix_epoch(SystemTime::now()).as_secs() as i64
}

/// Get current timestamp in milliseconds since UNIX epoch
/// Returns the number of milliseconds elapsed since January 1, 1970 00:00:00 UTC
/// This is useful for timestamps and timing operations
pub fn current_timestamp() -> i64 {
    safe_duration_since_unix_epoch(SystemTime::now()).as_millis() as i64
}

fn monotonic_elapsed() -> Duration {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
}

/// High-resolution monotonic time in milliseconds from a common process-local origin.
pub fn performance_now() -> f64 {
    monotonic_elapsed().as_secs_f64() * 1000.0
}

/// High-resolution monotonic time in whole microseconds from the same origin.
pub fn time_us() -> f64 {
    monotonic_elapsed().as_micros() as f64
}

/// High-resolution monotonic time in whole nanoseconds from the same origin.
pub fn time_ns() -> f64 {
    monotonic_elapsed().as_nanos() as f64
}

/// Format signed milliseconds as seconds, milliseconds, microseconds, or nanoseconds.
pub fn format_duration(ms: f64) -> String {
    let magnitude = ms.abs();
    if magnitude >= 1000.0 {
        format!("{:.2}s", ms / 1000.0)
    } else if magnitude >= 1.0 {
        format!("{ms:.2}ms")
    } else if magnitude >= 0.001 {
        format!("{:.2}μs", ms * 1000.0)
    } else {
        format!("{:.0}ns", ms * 1_000_000.0)
    }
}

/// Calculate elapsed time between two timestamps
/// Returns the difference in milliseconds
pub fn elapsed(start: f64, end: f64) -> f64 {
    end - start
}

const DATE_YEARS: std::ops::RangeInclusive<i32> = -262_143..=262_142;
const INVALID_DATE_RANGE: &str = "Invalid timestamp: value is out of supported range";
const INVALID_DATE_NUMBER: &str = "Invalid timestamp: value must be a finite number";

fn date_seconds(timestamp: f64) -> Result<i64, String> {
    if !timestamp.is_finite() {
        return Err(INVALID_DATE_NUMBER.to_string());
    }
    if timestamp < i64::MIN as f64 || timestamp >= i64::MAX as f64 {
        return Err(INVALID_DATE_RANGE.to_string());
    }
    Ok(timestamp as i64)
}

fn date_timestamp(seconds: i64) -> Result<UtcDateTime, String> {
    let date =
        UtcDateTime::from_unix_timestamp(seconds).map_err(|_| INVALID_DATE_RANGE.to_string())?;
    // Keep the previously supported civil-year range for Unix timestamps.
    if !DATE_YEARS.contains(&date.year()) {
        return Err(INVALID_DATE_RANGE.to_string());
    }
    Ok(date)
}

fn format_date_tokens(date: UtcDateTime, format_str: &str) -> String {
    let weekdays = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let year = date.year();
    let year = match year {
        0..=9999 => format!("{year:04}"),
        -9999..=-1 => format!("-{:04}", year.unsigned_abs()),
        _ => format!("{year:+}"),
    };
    format_str
        .replace("ddd", weekdays[usize::from(date.weekday().number_days_from_monday())])
        .replace("YYYY", &year)
        .replace("MM", &format!("{:02}", u8::from(date.month())))
        .replace("DD", &format!("{:02}", date.day()))
        .replace("HH", &format!("{:02}", date.hour()))
        .replace("mm", &format!("{:02}", date.minute()))
        .replace("ss", &format!("{:02}", date.second()))
}

/// Format a Unix timestamp using Kujo date tokens.
pub fn format_date(timestamp: f64, format_str: &str) -> String {
    match date_seconds(timestamp).and_then(date_timestamp) {
        Ok(date) => format_date_tokens(date, format_str),
        Err(error) => error,
    }
}

/// Format a Unix timestamp in an IANA time zone using the same replacement
/// tokens as `format_date`.
pub fn format_date_tz(timestamp: f64, format_str: &str, timezone: &str) -> Result<String, String> {
    use std::sync::{LazyLock, OnceLock};

    // Cache only the zones named in the bundled database. The exact-spelling
    // keys preserve Kujo's case-sensitive contract over a case-insensitive
    // TZif lookup, and the raw data avoids linking pre-parsed pointer tables.
    type ZoneCache = std::collections::HashMap<&'static str, OnceLock<Option<tz::TimeZone>>>;
    static ZONES: LazyLock<ZoneCache> = LazyLock::new(|| {
        tzdb::TZ_NAMES.iter().copied().map(|name| (name, OnceLock::new())).collect()
    });
    let seconds = date_seconds(timestamp)?;
    let cache = ZONES.get(timezone).ok_or_else(|| format!("Invalid time zone: {timezone}"))?;
    let utc = date_timestamp(seconds)?.unix_timestamp();
    let zone = cache
        .get_or_init(|| {
            tzdb::raw_tz_by_name(timezone).and_then(|data| tz::TimeZone::from_tz_data(data).ok())
        })
        .as_ref()
        .ok_or_else(|| format!("Invalid time zone: {timezone}"))?;
    let offset =
        zone.find_local_time_type(utc).map_err(|_| INVALID_DATE_RANGE.to_string())?.ut_offset();
    let local = UtcDateTime::from_unix_timestamp(utc + i64::from(offset))
        .map_err(|_| INVALID_DATE_RANGE.to_string())?;
    Ok(format_date_tokens(local, format_str))
}

/// Parse a date string to Unix timestamp
/// Supports format: "YYYY-MM-DD"
pub fn parse_date(date_str: &str, format: &str) -> Result<f64, String> {
    if "YYYY-MM-DD" != format {
        return Err(format!(
            "parse_date failed: unsupported format '{}' (expected 'YYYY-MM-DD')",
            format
        ));
    }

    let invalid_date =
        || format!("parse_date failed: '{date_str}' does not match format 'YYYY-MM-DD'");
    let small_component = |part: &str| {
        let part = part.trim_start();
        if part.len() > 2 || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        part.parse::<u8>().ok()
    };
    let mut parts = date_str.rsplitn(3, '-');
    let day = parts.next().and_then(small_component).ok_or_else(invalid_date)?;
    let month = parts
        .next()
        .and_then(small_component)
        .and_then(|month| time::Month::try_from(month).ok())
        .ok_or_else(invalid_date)?;
    let year = parts.next().ok_or_else(invalid_date)?.trim_start();
    if !year.starts_with(['+', '-']) && year.len() > 4 {
        return Err(invalid_date());
    }
    let year = year.parse::<i32>().map_err(|_| invalid_date())?;
    if !DATE_YEARS.contains(&year) {
        return Err(format!("parse_date failed: '{date_str}' is out of range"));
    }
    let date = Date::from_calendar_date(year, month, day).map_err(|_| invalid_date())?;
    Ok(date.midnight().assume_utc().unix_timestamp() as f64)
}

/// Parse an RFC 3339 timestamp and return Unix seconds, preserving the
/// instant represented by its required UTC offset.
pub fn parse_datetime(value: &str) -> Result<f64, String> {
    use time::format_description::well_known::Rfc3339;

    let parse = |input| {
        OffsetDateTime::parse(input, &Rfc3339)
            .map_err(|error| format!("parse_datetime failed: '{value}' is not RFC 3339 ({error})"))
    };
    let nanos = if value.get(17..19) == Some("60") {
        // OffsetDateTime clamps leap seconds. Parse the preceding second to
        // preserve accepted offset forms and fractions before advancing it.
        let mut previous_second = value.to_owned();
        previous_second.replace_range(17..19, "59");
        parse(&previous_second)?.unix_timestamp_nanos() + 1_000_000_000
    } else {
        parse(value)?.unix_timestamp_nanos()
    };
    Ok(nanos.div_euclid(1_000_000) as f64 / 1000.0)
}

fn kv_store_path() -> Result<PathBuf, String> {
    if let Ok(path) = env::var("KUJO_KV_PATH") {
        let trimmed = path.trim();
        if !trimmed.is_empty() {
            return Ok(PathBuf::from(trimmed));
        }
    }

    let cwd = env::current_dir().map_err(|error| {
        format!("Failed to determine current directory for kv store: {}", error)
    })?;
    Ok(cwd.join(".kujo_kv.json"))
}

fn load_kv_store(path: &Path) -> Result<HashMap<String, String>, String> {
    if !path.exists() {
        return Ok(HashMap::new());
    }

    let contents = fs::read_to_string(path)
        .map_err(|error| format!("Failed to read kv store '{}': {}", path.display(), error))?;

    if contents.trim().is_empty() {
        return Ok(HashMap::new());
    }

    serde_json::from_str::<HashMap<String, String>>(&contents)
        .map_err(|error| format!("Failed to parse kv store '{}': {}", path.display(), error))
}

fn save_kv_store(path: &Path, data: &HashMap<String, String>) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!("Failed to prepare kv store directory '{}': {}", parent.display(), error)
        })?;
    }

    let encoded = serde_json::to_string_pretty(data)
        .map_err(|error| format!("Failed to encode kv store: {}", error))?;
    fs::write(path, encoded)
        .map_err(|error| format!("Failed to write kv store '{}': {}", path.display(), error))
}

/// Persist a key/value pair in a lightweight local JSON store.
pub fn kv_set(key: &str, value: &str) -> Result<bool, String> {
    let path = kv_store_path()?;
    let mut data = load_kv_store(&path)?;
    data.insert(key.to_string(), value.to_string());
    save_kv_store(&path, &data)?;
    Ok(true)
}

/// Retrieve a value by key from the lightweight local JSON store.
pub fn kv_get(key: &str) -> Result<Option<String>, String> {
    let path = kv_store_path()?;
    let data = load_kv_store(&path)?;
    Ok(data.get(key).cloned())
}

/// System operation functions
/// Get environment variable value
/// Infrastructure for env.get() builtin
#[allow(dead_code)]
pub fn get_env(var_name: &str) -> String {
    env::var(var_name).unwrap_or_default()
}

/// Get environment variable or return default value if not set
/// Infrastructure for env.getOr() builtin
#[allow(dead_code)]
pub fn env_or(var_name: &str, default: &str) -> String {
    env::var(var_name).unwrap_or_else(|_| default.to_string())
}

/// Get environment variable and parse as integer
/// Infrastructure for env.getInt() builtin
#[allow(dead_code)]
pub fn env_int(var_name: &str) -> Result<i64, String> {
    match env::var(var_name) {
        Ok(val) => val.parse::<i64>().map_err(|_| {
            format!("Environment variable '{}' value '{}' is not a valid integer", var_name, val)
        }),
        Err(_) => Err(format!("Environment variable '{}' not found", var_name)),
    }
}

/// Get environment variable and parse as float
/// Infrastructure for env.getFloat() builtin
#[allow(dead_code)]
pub fn env_float(var_name: &str) -> Result<f64, String> {
    match env::var(var_name) {
        Ok(val) => val.parse::<f64>().map_err(|_| {
            format!("Environment variable '{}' value '{}' is not a valid float", var_name, val)
        }),
        Err(_) => Err(format!("Environment variable '{}' not found", var_name)),
    }
}

/// Get environment variable and parse as boolean
/// Accepts: "true", "1", "yes", "on" (case insensitive) as true
/// Infrastructure for env.getBool() builtin
#[allow(dead_code)]
pub fn env_bool(var_name: &str) -> Result<bool, String> {
    match env::var(var_name) {
        Ok(val) => {
            let val_lower = val.to_lowercase();
            match val_lower.as_str() {
                "true" | "1" | "yes" | "on" => Ok(true),
                "false" | "0" | "no" | "off" => Ok(false),
                _ => Err(format!(
                    "Environment variable '{}' value '{}' is not a valid bool",
                    var_name, val
                )),
            }
        }
        Err(_) => Err(format!("Environment variable '{}' not found", var_name)),
    }
}

/// Get required environment variable or error if not set
/// Infrastructure for env.require() builtin
#[allow(dead_code)]
pub fn env_required(var_name: &str) -> Result<String, String> {
    env::var(var_name)
        .map_err(|_| format!("Required environment variable '{}' is not set", var_name))
}

/// Set environment variable
/// Infrastructure for env.set() builtin
#[allow(dead_code)]
pub fn env_set(var_name: &str, value: &str) {
    env::set_var(var_name, value);
}

/// Get all environment variables as a HashMap
/// Infrastructure for env.list() builtin
#[allow(dead_code)]
pub fn env_list() -> HashMap<String, String> {
    env::vars().collect()
}

// The CLI launches one script per process. Keep its exact arguments across
// VM and interpreter worker threads, including an explicitly empty argv.
pub(crate) static SCRIPT_ARGV: OnceLock<Vec<String>> = OnceLock::new();

/// Get command-line arguments
pub fn get_args() -> Vec<String> {
    if let Some(args) = SCRIPT_ARGV.get() {
        return args.clone();
    }
    if cfg!(kujo_data) || crate::module::isolated_imports_enabled() {
        if let Ok(json) = env::var("KUJO_SCRIPT_ARGS_JSON") {
            if let Ok(args) = serde_json::from_str::<Vec<String>>(&json) {
                return args;
            }
        }
    }
    // Check if arguments were explicitly set via KUJO_SCRIPT_ARGS environment variable
    // This is used when arguments are passed via clap's trailing_var_arg
    if let Ok(args_str) = env::var("KUJO_SCRIPT_ARGS") {
        return args_str.split('\x1f').map(String::from).collect();
    }

    // This host-only option must not become an argument visible to the program.
    // Explicit trailing program arguments already returned above.
    let mut raw_args = env::args();
    let mut all_args = Vec::new();
    while let Some(argument) = raw_args.next() {
        if argument == "--measurements" {
            raw_args.next();
        } else if !argument.starts_with("--measurements=") {
            all_args.push(argument);
        }
    }

    // Filter out the kujo executable, subcommand, and script file
    // Example: ["kujo", "run", "script.kujo", "arg1", "arg2"] -> ["arg1", "arg2"]
    // Example: ["kujo", "script.kujo", "arg1"] -> ["arg1"]

    // Skip executable name
    let mut iter = all_args.iter().skip(1);

    // Check for subcommand (run, repl, etc.)
    if let Some(first) = iter.next() {
        if first == "run" || first == "check" || first == "format" {
            // Skip subcommand and script file
            iter.skip(1).cloned().collect()
        } else if first.ends_with(".kujo") {
            // No subcommand, just script file
            iter.cloned().collect()
        } else {
            // Return all remaining args
            std::iter::once(first.clone()).chain(iter.cloned()).collect()
        }
    } else {
        Vec::new()
    }
}

/// Sleep for specified milliseconds
/// Infrastructure for sleep() builtin
#[allow(dead_code)]
pub fn sleep_ms(ms: f64) {
    thread::sleep(Duration::from_millis(ms as u64));
}

fn validate_shell_command_text(command: &str) -> Result<(), String> {
    if command.trim().is_empty() {
        return Err(
            "command must not be empty; use spawn_process([...]) for structured argv execution"
                .to_string(),
        );
    }
    if command.contains('\0') {
        return Err("command contains NUL byte".to_string());
    }
    if command.contains('\n') || command.contains('\r') {
        return Err(
            "command contains newline; use spawn_process([...]) for structured argv execution"
                .to_string(),
        );
    }
    Ok(())
}

/// Execute a shell command and return output
/// Infrastructure for exec() builtin
#[allow(dead_code)]
pub fn execute_command(command: &str) -> String {
    if let Err(error) = validate_shell_command_text(command) {
        return format!("Error: {}", error);
    }

    if cfg!(target_os = "windows") {
        match Command::new("cmd").args(["/C", command]).output() {
            Ok(output) => String::from_utf8_lossy(&output.stdout).to_string(),
            Err(e) => format!("Error: {}", e),
        }
    } else {
        match Command::new("sh").arg("-c").arg(command).output() {
            Ok(output) => String::from_utf8_lossy(&output.stdout).to_string(),
            Err(e) => format!("Error: {}", e),
        }
    }
}

/// Path operation functions
/// Join path components
/// Infrastructure for path.join() builtin
#[allow(dead_code)]
pub fn join_path(parts: &[String]) -> String {
    let path: PathBuf = parts.iter().collect();
    path.to_string_lossy().to_string()
}

/// Get directory name from path
/// Infrastructure for path.dirname() builtin
#[allow(dead_code)]
pub fn dirname(path_str: &str) -> String {
    let path = Path::new(path_str);
    path.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|| String::from("/"))
}

/// Get base filename from path
/// Infrastructure for path.basename() builtin
#[allow(dead_code)]
pub fn basename(path_str: &str) -> String {
    let path = Path::new(path_str);
    path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default()
}

/// Check if path exists
/// Infrastructure for path.exists() builtin
#[allow(dead_code)]
pub fn path_exists(path_str: &str) -> bool {
    Path::new(path_str).exists()
}

// Patterns are immutable and include inline flags, so the complete pattern is the
// cache identity. Bound retained programs and keys; large patterns still compile
// normally without retention. No input text or replacement strings are cached.
const REGEX_CACHE_CAPACITY: usize = 32;
const REGEX_CACHE_MAX_KEY_BYTES: usize = 4096;
type RegexCache = std::collections::VecDeque<(String, Option<Arc<Regex>>)>;
static REGEX_CACHE: std::sync::OnceLock<Mutex<RegexCache>> = std::sync::OnceLock::new();

pub(crate) fn cached_regex(pattern: &str) -> Option<Arc<Regex>> {
    if pattern.len() > REGEX_CACHE_MAX_KEY_BYTES {
        return Regex::new(pattern).ok().map(Arc::new);
    }
    let cache = REGEX_CACHE.get_or_init(|| Mutex::new(RegexCache::new()));
    cached_regex_in(pattern, cache)
}

fn cached_regex_in(pattern: &str, cache: &Mutex<RegexCache>) -> Option<Arc<Regex>> {
    {
        let mut entries = cache.lock().unwrap_or_else(|error| error.into_inner());
        if let Some(index) = entries.iter().position(|(key, _)| key == pattern) {
            let entry = entries.remove(index).expect("located cache entry");
            let result = entry.1.clone();
            entries.push_back(entry);
            return result;
        }
    }
    // Compilation and matching never hold the cache lock.
    let compiled = Regex::new(pattern).ok().map(Arc::new);
    let mut entries = cache.lock().unwrap_or_else(|error| error.into_inner());
    if let Some((_, existing)) = entries.iter().find(|(key, _)| key == pattern) {
        return existing.clone();
    }
    if entries.len() == REGEX_CACHE_CAPACITY {
        entries.pop_front();
    }
    entries.push_back((pattern.to_string(), compiled.clone()));
    compiled
}

/// Check if string matches regex pattern.
#[allow(dead_code)]
pub fn regex_match(text: &str, pattern: &str) -> bool {
    match cached_regex(pattern) {
        Some(re) => re.is_match(text),
        None => false, // Invalid regex returns false
    }
}

/// Find all matches of regex pattern in text
/// Infrastructure for regex.findAll() builtin
#[allow(dead_code)]
pub fn regex_find_all(text: &str, pattern: &str) -> Vec<String> {
    match cached_regex(pattern) {
        Some(re) => re.find_iter(text).map(|m| m.as_str().to_string()).collect(),
        None => vec![], // Invalid regex returns empty array
    }
}

/// Replace all matches of regex pattern with replacement string
/// Infrastructure for regex.replace() builtin
#[allow(dead_code)]
pub fn regex_replace(text: &str, pattern: &str, replacement: &str) -> String {
    match cached_regex(pattern) {
        Some(re) => re.replace_all(text, replacement).to_string(),
        None => text.to_string(), // Invalid regex returns original text
    }
}

/// Split string by regex pattern
/// Infrastructure for regex.split() builtin
#[allow(dead_code)]
pub fn regex_split(text: &str, pattern: &str) -> Vec<String> {
    match cached_regex(pattern) {
        Some(re) => re.split(text).map(|s| s.to_string()).collect(),
        None => vec![text.to_string()], // Invalid regex returns original text as single element
    }
}

/// Array functions
pub(crate) fn array_insert_index(len: usize, index: i64) -> Result<usize, String> {
    let index = index as usize;
    if index > len {
        return Err(format!("insert() index {} out of bounds for array of length {}", index, len));
    }
    Ok(index)
}

/// Insert an item at a specific index
#[allow(dead_code)] // Public library API
pub fn array_insert(
    mut arr: Vec<Value>,
    index: i64,
    item: Value,
) -> Result<Vec<Value>, Arc<String>> {
    let index = array_insert_index(arr.len(), index).map_err(Arc::new)?;
    arr.insert(index, item);
    Ok(arr)
}

/// Remove the first occurrence of an item
#[allow(dead_code)] // Public library API
pub fn array_remove(mut arr: Vec<Value>, item: &Value) -> Vec<Value> {
    if let Some(index) = array_item_position(&arr, item) {
        arr.remove(index);
    }
    arr
}

pub(crate) fn array_remove_index(len: usize, index: i64) -> Result<usize, String> {
    let index = index as usize;
    if index >= len {
        return Err(format!(
            "remove_at() index {} out of bounds for array of length {}",
            index, len
        ));
    }
    Ok(index)
}

/// Remove an item at a specific index
#[allow(dead_code)] // Public library API
pub fn array_remove_at(
    mut arr: Vec<Value>,
    index: i64,
) -> Result<(Vec<Value>, Value), Arc<String>> {
    let index = array_remove_index(arr.len(), index).map_err(Arc::new)?;
    let removed = arr.remove(index);
    Ok((arr, removed))
}

/// Clear all items from an array
pub fn array_clear() -> Vec<Value> {
    Vec::new()
}

pub(crate) fn array_item_position(arr: &[Value], item: &Value) -> Option<usize> {
    arr.iter().position(|x| match (x, item) {
        (Value::Int(a), Value::Int(b)) => a == b,
        (Value::Float(a), Value::Float(b)) => a == b,
        (Value::Str(a), Value::Str(b)) => a.as_ref() == b.as_ref(),
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Null, Value::Null) => true,
        _ => false,
    })
}

/// Find the index of the first occurrence of an item
pub fn array_index_of(arr: &[Value], item: &Value) -> i64 {
    array_item_position(arr, item).map_or(-1, |index| index as i64)
}

/// Check if an array contains an item
pub fn array_contains(arr: &[Value], item: &Value) -> bool {
    arr.iter().any(|x| match (x, item) {
        (Value::Int(a), Value::Int(b)) => a == b,
        (Value::Float(a), Value::Float(b)) => a == b,
        (Value::Str(a), Value::Str(b)) => a == b,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Null, Value::Null) => true,
        _ => false,
    })
}

/// Advanced array methods
/// Split array into chunks of specified size
/// Last chunk may be smaller if array length is not divisible by chunk_size
pub fn array_chunk(arr: &[Value], chunk_size: i64) -> Vec<Value> {
    if chunk_size <= 0 {
        return vec![Value::Array(Arc::new(arr.to_vec()))];
    }

    let size = chunk_size as usize;
    let chunks: Vec<Value> =
        arr.chunks(size).map(|chunk| Value::Array(Arc::new(chunk.to_vec()))).collect();

    chunks
}

/// Flatten nested arrays by one level
/// [[1,2], [3,4]] → [1,2,3,4]
pub fn array_flatten(arr: &[Value]) -> Vec<Value> {
    let mut result = Vec::new();

    for item in arr {
        match item {
            Value::Array(inner) => result.extend(inner.iter().cloned()),
            other => result.push(other.clone()),
        }
    }

    result
}

/// Zip two arrays together into array of pairs
/// [1,2,3].zip([4,5,6]) → [[1,4], [2,5], [3,6]]
pub fn array_zip(arr1: &[Value], arr2: &[Value]) -> Vec<Value> {
    arr1.iter()
        .zip(arr2.iter())
        .map(|(a, b)| Value::Array(Arc::new(vec![a.clone(), b.clone()])))
        .collect()
}

/// Add index to each element
/// ["a", "b"] → [[0, "a"], [1, "b"]]
pub fn array_enumerate(arr: &[Value]) -> Vec<Value> {
    arr.iter()
        .enumerate()
        .map(|(i, v)| Value::Array(Arc::new(vec![Value::Int(i as i64), v.clone()])))
        .collect()
}

/// Take first n elements
pub fn array_take(arr: &[Value], n: i64) -> Vec<Value> {
    if n <= 0 {
        return Vec::new();
    }

    let count = (n as usize).min(arr.len());
    arr[..count].to_vec()
}

/// Skip first n elements
pub fn array_skip(arr: &[Value], n: i64) -> Vec<Value> {
    if n <= 0 {
        return arr.to_vec();
    }

    let skip_count = (n as usize).min(arr.len());
    arr[skip_count..].to_vec()
}

/// Create sliding windows of specified size
/// [1,2,3,4].windows(2) → [[1,2], [2,3], [3,4]]
pub fn array_windows(arr: &[Value], window_size: i64) -> Vec<Value> {
    if window_size <= 0 || arr.len() < window_size as usize {
        return Vec::new();
    }

    let size = window_size as usize;
    arr.windows(size).map(|window| Value::Array(Arc::new(window.to_vec()))).collect()
}

/// Advanced dict methods
/// Invert a dictionary (swap keys and values)
/// Keys must convert to valid dict keys
pub fn dict_invert(dict: &DictMap) -> DictMap {
    let mut result = DictMap::default();

    for (key, value) in dict {
        let new_key = match value {
            Value::Str(s) => s.as_ref().clone(),
            Value::Int(n) => n.to_string(),
            Value::Float(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            _ => continue, // Skip non-primitive values
        };
        result.insert(Arc::from(new_key), Value::Str(Arc::new(key.to_string())));
    }

    result
}

/// HTTP Client Functions
/// Make an HTTP GET request
/// Returns a dictionary with status, body, and headers
/// Infrastructure for http.get() builtin
#[allow(dead_code)]
#[cfg(feature = "runtime-network")]
pub fn http_get(url: &str) -> Result<DictMap, String> {
    network_policy::enforce_http_url_destination_policy(url, "HTTP GET")?;
    let url = url.to_string();
    network_policy::run_blocking_http_task("HTTP GET", move || {
        let client = network_policy::build_http_client_for_url(
            &url,
            network_policy::default_http_timeout(),
        )?;
        let response = client.get(&url).send().map_err(|e| format!("HTTP GET failed: {}", e))?;
        http_response_to_dict("HTTP GET", response)
    })
}

#[cfg(feature = "runtime-network")]
fn http_response_to_dict(
    surface: &str,
    response: reqwest::blocking::Response,
) -> Result<DictMap, String> {
    let (status, _headers, body_bytes) =
        network_policy::read_http_response_bytes(response, surface)?;
    let mut result = DictMap::default();
    result.insert("status".into(), Value::Int(status as i64));
    result.insert(
        "body".into(),
        Value::Str(Arc::new(String::from_utf8_lossy(&body_bytes).to_string())),
    );
    Ok(result)
}

/// Make an HTTP POST request with JSON body
/// body_json should be a stringified JSON
/// Infrastructure for http.post() builtin
#[allow(dead_code)]
#[cfg(feature = "runtime-network")]
pub fn http_post(url: &str, body_json: &str) -> Result<DictMap, String> {
    network_policy::enforce_http_url_destination_policy(url, "HTTP POST")?;
    let url = url.to_string();
    let body_json = body_json.to_string();
    network_policy::run_blocking_http_task("HTTP POST", move || {
        let client = network_policy::build_http_client_for_url(
            &url,
            network_policy::default_http_timeout(),
        )?;
        let response = client
            .post(&url)
            .header("Content-Type", "application/json")
            .body(body_json)
            .send()
            .map_err(|e| format!("HTTP POST failed: {}", e))?;
        http_response_to_dict("HTTP POST", response)
    })
}

/// Make an HTTP PUT request with JSON body
/// Infrastructure for http.put() builtin
#[allow(dead_code)]
#[cfg(feature = "runtime-network")]
pub fn http_put(url: &str, body_json: &str) -> Result<DictMap, String> {
    network_policy::enforce_http_url_destination_policy(url, "HTTP PUT")?;
    let url = url.to_string();
    let body_json = body_json.to_string();
    network_policy::run_blocking_http_task("HTTP PUT", move || {
        let client = network_policy::build_http_client_for_url(
            &url,
            network_policy::default_http_timeout(),
        )?;
        let response = client
            .put(&url)
            .header("Content-Type", "application/json")
            .body(body_json)
            .send()
            .map_err(|e| format!("HTTP PUT failed: {}", e))?;
        http_response_to_dict("HTTP PUT", response)
    })
}

/// Make an HTTP DELETE request
/// Infrastructure for http.delete() builtin
#[allow(dead_code)]
#[cfg(feature = "runtime-network")]
pub fn http_delete(url: &str) -> Result<DictMap, String> {
    network_policy::enforce_http_url_destination_policy(url, "HTTP DELETE")?;
    let url = url.to_string();
    network_policy::run_blocking_http_task("HTTP DELETE", move || {
        let client = network_policy::build_http_client_for_url(
            &url,
            network_policy::default_http_timeout(),
        )?;
        let response =
            client.delete(&url).send().map_err(|e| format!("HTTP DELETE failed: {}", e))?;
        http_response_to_dict("HTTP DELETE", response)
    })
}

/// Make an HTTP GET request and return binary data
/// Infrastructure for http.getBinary() builtin
#[allow(dead_code)]
#[cfg(feature = "runtime-network")]
pub fn http_get_binary(url: &str) -> Result<Vec<u8>, String> {
    network_policy::enforce_http_url_destination_policy(url, "HTTP GET request")?;
    let url = url.to_string();
    network_policy::run_blocking_http_task("HTTP GET request", move || {
        let client = network_policy::build_http_client_for_url(
            &url,
            network_policy::default_http_timeout(),
        )?;
        let response =
            client.get(&url).send().map_err(|e| format!("HTTP GET request failed: {}", e))?;
        if !response.status().is_success() {
            return Err(format!("HTTP GET failed with status: {}", response.status()));
        }
        let (_, _, body_bytes) =
            network_policy::read_http_response_bytes(response, "HTTP GET request")?;
        Ok(body_bytes)
    })
}

/// Encode bytes to base64 string
/// Infrastructure for base64.encode() builtin
#[allow(dead_code)]
pub fn encode_base64(bytes: &[u8]) -> String {
    base64_simd::STANDARD.encode_to_string(bytes)
}

/// Percent-encode one UTF-8 URI component using the RFC 3986 unreserved set.
#[allow(dead_code)]
pub fn encode_uri_component(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(*byte as char);
        } else {
            encoded.push('%');
            encoded.push(HEX[(byte >> 4) as usize] as char);
            encoded.push(HEX[(byte & 0x0f) as usize] as char);
        }
    }
    encoded
}

/// Strictly percent-decode one UTF-8 URI component.
///
/// This intentionally leaves `+` unchanged because plus-as-space is an
/// `application/x-www-form-urlencoded` convention rather than URI syntax.
/// Callers parsing HTML forms can replace `+` with a space before decoding.
#[allow(dead_code)]
pub fn decode_uri_component(value: &str) -> Result<String, String> {
    fn hex_nibble(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    }

    let source = value.as_bytes();
    let mut decoded = Vec::with_capacity(source.len());
    let mut index = 0;
    while index < source.len() {
        if source[index] != b'%' {
            decoded.push(source[index]);
            index += 1;
            continue;
        }
        if index + 2 >= source.len() {
            return Err("decode_uri_component contains an incomplete percent escape".to_string());
        }
        let Some(high) = hex_nibble(source[index + 1]) else {
            return Err("decode_uri_component contains an invalid percent escape".to_string());
        };
        let Some(low) = hex_nibble(source[index + 2]) else {
            return Err("decode_uri_component contains an invalid percent escape".to_string());
        };
        decoded.push((high << 4) | low);
        index += 3;
    }
    String::from_utf8(decoded)
        .map_err(|_| "decode_uri_component result is not valid UTF-8".to_string())
}

/// Decode base64 string to bytes
/// Infrastructure for base64.decode() builtin
#[allow(dead_code)]
pub fn decode_base64(s: &str) -> Result<Vec<u8>, String> {
    if let Ok(bytes) = base64_simd::STANDARD.decode_to_vec(s.as_bytes()) {
        return Ok(bytes);
    }
    // Keep the original decoder’s exact diagnostics on malformed input.
    general_purpose::STANDARD.decode(s).map_err(|e| format!("Base64 decode error: {}", e))
}

/// Decode a base64 string as strict UTF-8 text without filesystem round trips.
#[allow(dead_code)]
pub fn decode_base64_utf8(s: &str) -> Result<String, String> {
    let bytes = decode_base64(s)?;
    String::from_utf8(bytes).map_err(|_| "Base64 decoded value is not valid UTF-8".to_string())
}

pub(crate) enum StrictCharset {
    Utf8,
    Ascii,
    Latin1,
    Registered(&'static encoding_rs::Encoding),
}

pub(crate) fn strict_charset(label: &str) -> Result<(String, StrictCharset), String> {
    let normalized = label.trim().to_ascii_lowercase();
    if normalized.is_empty()
        || normalized.len() > 64
        || !normalized
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return Err("decode_charset label is invalid".to_string());
    }
    let resolved = match normalized.as_str() {
        "utf-8" | "utf8" => ("utf-8".to_string(), StrictCharset::Utf8),
        "us-ascii" | "ascii" => ("us-ascii".to_string(), StrictCharset::Ascii),
        "iso-8859-1" | "iso_8859-1" | "latin1" | "latin-1" => {
            ("iso-8859-1".to_string(), StrictCharset::Latin1)
        }
        _ => {
            let encoding = encoding_rs::Encoding::for_label_no_replacement(normalized.as_bytes())
                .ok_or_else(|| "decode_charset label is unsupported".to_string())?;
            (encoding.name().to_ascii_lowercase(), StrictCharset::Registered(encoding))
        }
    };
    Ok(resolved)
}

/// Decode bounded bytes with an explicit registered character-set label.
///
/// This is strict: malformed input is rejected rather than replaced. ISO-8859-1
/// retains its MIME meaning instead of the browser-compatible Windows-1252
/// alias used by the Encoding Standard.
#[allow(dead_code)]
pub fn decode_charset(bytes: &[u8], label: &str, max_output_bytes: i64) -> Result<String, String> {
    const MAX_BYTES: usize = 64 * 1024 * 1024;
    let max_output = usize::try_from(max_output_bytes)
        .ok()
        .filter(|value| *value > 0 && *value <= MAX_BYTES)
        .ok_or_else(|| {
            "decode_charset maximum output bytes must be between 1 and 67108864".to_string()
        })?;
    if bytes.len() > MAX_BYTES {
        return Err("decode_charset input exceeds 67108864 bytes".to_string());
    }
    let (_, charset) = strict_charset(label)?;
    let decoded = match charset {
        StrictCharset::Utf8 => String::from_utf8(bytes.to_vec())
            .map_err(|_| "decode_charset input is invalid for the selected charset".to_string())?,
        StrictCharset::Ascii => {
            if !bytes.is_ascii() {
                return Err("decode_charset input is invalid for the selected charset".to_string());
            }
            String::from_utf8(bytes.to_vec()).map_err(|_| {
                "decode_charset input is invalid for the selected charset".to_string()
            })?
        }
        StrictCharset::Latin1 => bytes.iter().map(|byte| char::from(*byte)).collect(),
        StrictCharset::Registered(encoding) => encoding
            .decode_without_bom_handling_and_without_replacement(bytes)
            .ok_or_else(|| "decode_charset input is invalid for the selected charset".to_string())?
            .into_owned(),
    };
    if decoded.len() > max_output {
        return Err("decode_charset output exceeds configured limit".to_string());
    }
    Ok(decoded)
}

/// JWT Authentication Functions
/// JWT Claims structure for encoding/decoding
#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    #[serde(flatten)]
    data: HashMap<String, serde_json::Value>,
}

/// Encode a JWT token from a dictionary payload and secret key
/// jwt_encode(payload_dict, secret_key) -> token string
pub fn jwt_encode(payload: &DictMap, secret: &str) -> Result<String, String> {
    // Convert Kujo dictionary to JSON claims
    let mut claims_data = HashMap::new();
    for (key, value) in payload {
        let json_value = kujo_value_to_json(value)
            .map_err(|e| format!("Failed to convert payload to JSON: {}", e))?;
        claims_data.insert(key.to_string(), json_value);
    }

    let claims = Claims { data: claims_data };

    // Encode JWT with HS256 algorithm
    encode_with_provider(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
        jwt_crypto::provider(),
    )
    .map_err(|e| format!("JWT encoding error: {}", e))
}

/// Decode a JWT token and return the payload as a dictionary
/// jwt_decode(token, secret_key) -> payload dictionary
pub fn jwt_decode(token: &str, secret: &str) -> Result<DictMap, String> {
    // Create validation without requiring expiry
    let mut validation = Validation::new(Algorithm::HS256);
    validation.required_spec_claims.clear(); // Don't require any specific claims
    validation.validate_exp = false; // Don't validate expiration by default

    // Decode JWT
    let token_data = decode_with_provider::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
        jwt_crypto::provider(),
    )
    .map_err(|e| format!("JWT decoding error: {}", e))?;

    // Convert claims back to Kujo dictionary
    let mut result = DictMap::default();
    for (key, json_value) in token_data.claims.data {
        result.insert(key.into(), json_to_kujo_value(json_value));
    }

    Ok(result)
}

/// Verify a JWT token signature and basic validity checks.
pub fn jwt_verify(token: &str, secret: &str) -> bool {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.required_spec_claims.clear();
    validation.validate_exp = true;

    decode_with_provider::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
        jwt_crypto::provider(),
    )
    .is_ok()
}

/// OAuth2 Helper Functions
/// Create an OAuth2 authorization URL
/// oauth2_auth_url(client_id, redirect_uri, auth_url, scope) -> authorization URL
pub fn oauth2_auth_url(client_id: &str, redirect_uri: &str, auth_url: &str, scope: &str) -> String {
    // Generate a simple state parameter for CSRF protection
    let state = format!("{:x}", rand::random::<u64>());

    format!(
        "{}?client_id={}&redirect_uri={}&response_type=code&scope={}&state={}",
        auth_url,
        urlencoding::encode(client_id),
        urlencoding::encode(redirect_uri),
        urlencoding::encode(scope),
        state
    )
}

/// Exchange OAuth2 authorization code for access token
/// oauth2_get_token(code, client_id, client_secret, token_url, redirect_uri) -> token info dict
#[cfg(feature = "runtime-network")]
pub fn oauth2_get_token(
    code: &str,
    client_id: &str,
    client_secret: &str,
    token_url: &str,
    redirect_uri: &str,
) -> Result<DictMap, String> {
    network_policy::enforce_http_url_destination_policy(token_url, "OAuth2 token request")?;
    let code = code.to_string();
    let client_id = client_id.to_string();
    let client_secret = client_secret.to_string();
    let token_url = token_url.to_string();
    let redirect_uri = redirect_uri.to_string();

    network_policy::run_blocking_http_task("OAuth2 token request", move || {
        let client = network_policy::build_http_client_for_url(
            &token_url,
            network_policy::default_http_timeout(),
        )?;
        let params = [
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
        ];

        let response = client
            .post(&token_url)
            .form(&params)
            .send()
            .map_err(|e| format!("OAuth2 token request failed: {}", e))?;

        let status = response.status().as_u16();
        let (_, _, body_bytes) =
            network_policy::read_http_response_bytes(response, "OAuth2 token request")?;
        let body = String::from_utf8_lossy(&body_bytes).to_string();

        if !(200..300).contains(&status) {
            return Err(format!("OAuth2 token request failed with status {}: {}", status, body));
        }

        match serde_json::from_str::<serde_json::Value>(&body) {
            Ok(json) => {
                let mut result = DictMap::default();
                if let Some(obj) = json.as_object() {
                    for (key, val) in obj {
                        result.insert(key.clone().into(), json_to_kujo_value(val.clone()));
                    }
                }
                Ok(result)
            }
            Err(e) => Err(format!("Failed to parse OAuth2 token response: {}", e)),
        }
    })
}

/// HTTP Streaming Functions
/// Stream data structure to hold ongoing stream state
#[allow(dead_code)] // Infrastructure for future streaming enhancements
pub struct HttpStream {
    pub url: String,
    pub chunk_size: usize,
    pub position: usize,
    pub data: Vec<u8>,
}

/// Start an HTTP GET stream
/// http_get_stream(url) -> stream handle (as dictionary with internal state)
/// Infrastructure for http.getStream() builtin
#[allow(dead_code)]
#[cfg(feature = "runtime-network")]
pub fn http_get_stream(url: &str) -> Result<Vec<u8>, String> {
    // For now, we'll fetch the entire response but allow chunked reading
    // In a real implementation, this would use async streaming
    network_policy::enforce_http_url_destination_policy(url, "HTTP GET stream")?;
    let url = url.to_string();
    network_policy::run_blocking_http_task("HTTP GET stream", move || {
        let client = network_policy::build_http_client_for_url(
            &url,
            network_policy::default_http_timeout(),
        )?;
        let response = client
            .get(&url)
            .send()
            .map_err(|e| format!("HTTP GET stream request failed: {}", e))?;
        if !response.status().is_success() {
            return Err(format!("HTTP GET stream failed with status: {}", response.status()));
        }
        let (_, _, body_bytes) =
            network_policy::read_http_response_bytes(response, "HTTP GET stream")?;
        Ok(body_bytes)
    })
}

#[cfg(feature = "runtime-network")]
fn apply_http_headers(
    mut request: reqwest::blocking::RequestBuilder,
    headers: &[(String, String)],
    surface: &str,
) -> Result<reqwest::blocking::RequestBuilder, String> {
    for (name, value) in headers {
        let header_name = reqwest::header::HeaderName::from_bytes(name.as_bytes())
            .map_err(|error| format!("{} failed: invalid header name: {}", surface, error))?;
        let header_value = reqwest::header::HeaderValue::from_str(value)
            .map_err(|error| format!("{} failed: invalid header value: {}", surface, error))?;
        request = request.header(header_name, header_value);
    }
    Ok(request)
}

/// Stream an HTTP response body directly to a file with a strict byte limit.
/// The destination is published by same-directory atomic rename only after the
/// response is complete and durable, so failures never expose partial output.
#[cfg(feature = "runtime-network")]
pub fn http_download_file(
    url: &str,
    output_path: &str,
    headers: Vec<(String, String)>,
    max_bytes: u64,
    overwrite: bool,
    timeout: Duration,
    force_deny_private: bool,
    pin_dns: bool,
    follow_redirects: bool,
) -> Result<DictMap, String> {
    const SURFACE: &str = "HTTP file download";
    if max_bytes == 0 {
        return Err(format!("{} failed: max_bytes must be positive", SURFACE));
    }
    network_policy::enforce_http_url_destination_policy(url, SURFACE)?;

    let url = url.to_string();
    let output_path = PathBuf::from(output_path);
    network_policy::run_blocking_http_task(SURFACE, move || {
        if output_path.exists() && !overwrite {
            return Err(format!(
                "{} failed: destination '{}' already exists",
                SURFACE,
                output_path.display()
            ));
        }
        let parent = output_path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent).map_err(|error| {
            format!("{} failed to create destination directory: {}", SURFACE, error)
        })?;
        let temp_path = parent.join(format!(".kujo-download-{}.tmp", Uuid::new_v4()));
        let operation = (|| -> Result<DictMap, String> {
            let client = network_policy::build_policy_http_client(
                &url,
                timeout,
                force_deny_private,
                pin_dns,
                follow_redirects,
                SURFACE,
            )?;
            let request = apply_http_headers(client.get(&url), &headers, SURFACE)?;
            let mut response =
                request.send().map_err(|error| format!("{} request failed: {}", SURFACE, error))?;
            let status = response.status().as_u16();
            if !response.status().is_success() {
                return Err(format!("{} failed with status {}", SURFACE, status));
            }
            if let Some(length) = response.content_length() {
                if length > max_bytes {
                    return Err(format!(
                        "{} failed: content length {} exceeds max_bytes {}",
                        SURFACE, length, max_bytes
                    ));
                }
            }

            let mut output_options = OpenOptions::new();
            output_options.write(true).create_new(true);
            #[cfg(unix)]
            output_options.mode(0o600);
            let mut output = output_options.open(&temp_path).map_err(|error| {
                format!("{} failed to create temporary file: {}", SURFACE, error)
            })?;
            let mut hasher = Sha256::new();
            let mut total = 0_u64;
            let mut buffer = vec![0_u8; 64 * 1024];
            loop {
                let count = response.read(&mut buffer).map_err(|error| {
                    format!("{} failed while reading response: {}", SURFACE, error)
                })?;
                if count == 0 {
                    break;
                }
                total = total
                    .checked_add(count as u64)
                    .ok_or_else(|| format!("{} failed: response byte count overflow", SURFACE))?;
                if total > max_bytes {
                    return Err(format!(
                        "{} failed: response exceeds max_bytes {}",
                        SURFACE, max_bytes
                    ));
                }
                output.write_all(&buffer[..count]).map_err(|error| {
                    format!("{} failed while writing output: {}", SURFACE, error)
                })?;
                hasher.update(&buffer[..count]);
            }
            output
                .sync_all()
                .map_err(|error| format!("{} failed to sync output: {}", SURFACE, error))?;
            drop(output);
            fs::rename(&temp_path, &output_path)
                .map_err(|error| format!("{} failed to publish output: {}", SURFACE, error))?;

            let mut result = DictMap::default();
            result.insert("status".into(), Value::Int(status as i64));
            result.insert("bytes".into(), Value::Int(total as i64));
            result
                .insert("sha256".into(), Value::Str(Arc::new(format!("{:x}", hasher.finalize()))));
            result.insert(
                "path".into(),
                Value::Str(Arc::new(output_path.to_string_lossy().to_string())),
            );
            Ok(result)
        })();
        if operation.is_err() {
            let _ = fs::remove_file(&temp_path);
        }
        operation
    })
}

/// Stream a file as an HTTP request body without materializing or base64
/// encoding it. The response is bounded independently from the upload size.
#[cfg(feature = "runtime-network")]
pub fn http_upload_file(
    url: &str,
    input_path: &str,
    method: &str,
    headers: Vec<(String, String)>,
    max_response_bytes: usize,
    timeout: Duration,
    force_deny_private: bool,
    pin_dns: bool,
    follow_redirects: bool,
) -> Result<DictMap, String> {
    const SURFACE: &str = "HTTP file upload";
    if max_response_bytes == 0 || max_response_bytes > network_policy::MAX_NETWORK_BODY_BYTES {
        return Err(format!(
            "{} failed: max_response_bytes must be between 1 and {}",
            SURFACE,
            network_policy::MAX_NETWORK_BODY_BYTES
        ));
    }
    network_policy::enforce_http_url_destination_policy(url, SURFACE)?;
    let method = reqwest::Method::from_bytes(method.as_bytes())
        .map_err(|error| format!("{} failed: invalid HTTP method: {}", SURFACE, error))?;
    if method != reqwest::Method::POST && method != reqwest::Method::PUT {
        return Err(format!("{} failed: method must be POST or PUT", SURFACE));
    }

    let url = url.to_string();
    let input_path = PathBuf::from(input_path);
    network_policy::run_blocking_http_task(SURFACE, move || {
        let input = File::open(&input_path)
            .map_err(|error| format!("{} failed to open input file: {}", SURFACE, error))?;
        let input_bytes = input
            .metadata()
            .map_err(|error| format!("{} failed to inspect input file: {}", SURFACE, error))?
            .len();
        let client = network_policy::build_policy_http_client(
            &url,
            timeout,
            force_deny_private,
            pin_dns,
            follow_redirects,
            SURFACE,
        )?;
        let request = client
            .request(method, &url)
            .header(reqwest::header::CONTENT_LENGTH, input_bytes)
            .body(reqwest::blocking::Body::new(input));
        let request = apply_http_headers(request, &headers, SURFACE)?;
        let response =
            request.send().map_err(|error| format!("{} request failed: {}", SURFACE, error))?;
        let status = response.status().as_u16();
        let mut limited = response.take((max_response_bytes as u64).saturating_add(1));
        let mut body = Vec::new();
        limited
            .read_to_end(&mut body)
            .map_err(|error| format!("{} failed while reading response: {}", SURFACE, error))?;
        if body.len() > max_response_bytes {
            return Err(format!(
                "{} failed: response exceeds max_response_bytes {}",
                SURFACE, max_response_bytes
            ));
        }

        let mut result = DictMap::default();
        result.insert("status".into(), Value::Int(status as i64));
        result.insert("uploaded_bytes".into(), Value::Int(input_bytes as i64));
        result.insert(
            "body".into(),
            Value::Str(Arc::new(String::from_utf8_lossy(&body).to_string())),
        );
        Ok(result)
    })
}

/// Assert & Debug Functions
/// Assert that a condition is true, throw error if false
/// assert(condition, message) - Throws error with message if condition is false
pub fn assert_condition(condition: bool, message: Option<&str>) -> Result<(), String> {
    if !condition {
        let error_msg = message.unwrap_or("Assertion failed");
        return Err(error_msg.to_string());
    }
    Ok(())
}

/// Format a value for debug output
pub fn format_debug_value(value: &Value) -> String {
    match value {
        Value::Int(n) => format!("Int({})", n),
        Value::Float(n) => format!("Float({})", n),
        Value::Str(s) => format!("String(\"{}\")", s.as_ref()),
        Value::Secret(_) => "Secret(***)".to_string(),
        Value::Bool(b) => format!("Bool({})", b),
        Value::Null => "Null".to_string(),
        Value::Array(arr) => {
            let items: Vec<String> = arr.iter().map(format_debug_value).collect();
            format!("Array[{}]", items.join(", "))
        }
        Value::Dict(dict) => {
            let mut keys: Vec<&Arc<str>> = dict.keys().collect();
            keys.sort_by(|a, b| a.as_ref().cmp(b.as_ref()));
            let items: Vec<String> = keys
                .iter()
                .map(|k| format!("{}: {}", k, format_debug_value(dict.get(k.as_ref()).unwrap())))
                .collect();
            format!("Dict{{{}}}", items.join(", "))
        }
        Value::FixedDict { keys, values } => {
            let mut pairs: Vec<(&Arc<str>, &Value)> = keys.iter().zip(values.iter()).collect();
            pairs.sort_by(|(a, _), (b, _)| a.as_ref().cmp(b.as_ref()));
            let items: Vec<String> =
                pairs.iter().map(|(k, v)| format!("{}: {}", k, format_debug_value(v))).collect();
            format!("Dict{{{}}}", items.join(", "))
        }
        Value::IntDict(dict) => {
            let mut keys: Vec<i64> = dict.keys().copied().collect();
            keys.sort();
            let items: Vec<String> = keys
                .iter()
                .map(|k| format!("{}: {}", k, format_debug_value(dict.get(k).unwrap())))
                .collect();
            format!("Dict{{{}}}", items.join(", "))
        }
        Value::DenseIntDict(values) => {
            let items: Vec<String> = values
                .iter()
                .enumerate()
                .map(|(index, value)| format!("{}: {}", index, format_debug_value(value)))
                .collect();
            format!("Dict{{{}}}", items.join(", "))
        }
        Value::DenseIntDictInt(values) => {
            let items: Vec<String> = values
                .iter()
                .enumerate()
                .map(|(index, value)| match value {
                    Some(value) => format!("{}: {}", index, value),
                    None => format!("{}: null", index),
                })
                .collect();
            format!("Dict{{{}}}", items.join(", "))
        }
        Value::DenseIntDictIntFull(values) => {
            let items: Vec<String> = values
                .iter()
                .enumerate()
                .map(|(index, value)| format!("{}: {}", index, value))
                .collect();
            format!("Dict{{{}}}", items.join(", "))
        }
        Value::Function(_, _, _) => "Function".to_string(),
        Value::AsyncFunction(_, _, _) => "AsyncFunction".to_string(),
        Value::NativeFunction(name) => format!("NativeFunction({})", name),
        Value::BytecodeFunction { chunk, .. } => {
            let name = chunk.name.as_deref().unwrap_or("<lambda>");
            format!("BytecodeFunction({})", name)
        }
        Value::BytecodeGenerator { state } => {
            let gen_state = state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            format!("BytecodeGenerator(exhausted: {})", gen_state.is_exhausted)
        }
        Value::ArrayMarker => "ArrayMarker".to_string(),
        Value::Struct { name, .. } => format!("Struct({})", name),
        Value::StructDef { name, .. } => format!("StructDef({})", name),
        Value::Tagged { tag, fields } => {
            let items: Vec<String> =
                fields.iter().map(|(k, v)| format!("{}: {}", k, format_debug_value(v))).collect();
            format!("{}{{ {} }}", tag, items.join(", "))
        }
        Value::Bytes(bytes) => format!("Bytes({} bytes)", bytes.len()),
        Value::Set(set) => {
            let items: Vec<String> = set.iter().map(format_debug_value).collect();
            format!("Set{{{}}}", items.join(", "))
        }
        Value::Queue(queue) => {
            let items: Vec<String> = queue.iter().map(format_debug_value).collect();
            format!("Queue[{}]", items.join(", "))
        }
        Value::Stack(stack) => {
            let items: Vec<String> = stack.iter().map(format_debug_value).collect();
            format!("Stack[{}]", items.join(", "))
        }
        Value::Return(val) => format!("Return({})", format_debug_value(val)),
        Value::Error(msg) => format!("Error(\"{}\")", msg),
        Value::ErrorObject { message, .. } => format!("ErrorObject(\"{}\")", message),
        Value::Enum(name) => format!("Enum({})", name),
        Value::Channel(_) => "Channel".to_string(),
        Value::HttpServer { host, port, .. } => {
            format!("HttpServer(host: {}, port: {})", host, port)
        }
        Value::HttpResponse { status, .. } => format!("HttpResponse(status: {})", status),
        Value::HttpStreamingResponse { status, .. } => {
            format!("HttpStreamingResponse(status: {})", status)
        }
        #[cfg(feature = "runtime-db")]
        Value::Database { db_type, .. } => format!("Database(type: {})", db_type),
        #[cfg(feature = "runtime-db")]
        Value::DatabasePool { .. } => "DatabasePool".to_string(),
        #[cfg(feature = "runtime-image")]
        Value::Image { format, .. } => format!("Image(format: {})", format),
        #[cfg(feature = "runtime-archive")]
        Value::ZipArchive { path, .. } => format!("ZipArchive(path: {})", path),
        Value::TcpListener { addr, .. } => format!("TcpListener(addr: {})", addr),
        Value::TcpStream { peer_addr, .. } => format!("TcpStream(peer: {})", peer_addr),
        #[cfg(not(kujo_data))]
        Value::TlsStream { peer_addr, protocol, cipher, .. } => {
            format!("TlsStream(peer: {}, protocol: {}, cipher: {})", peer_addr, protocol, cipher)
        }
        #[cfg(not(kujo_data))]
        Value::TlsAcceptor { certificate_sha256, min_protocol, .. } => {
            format!(
                "TlsAcceptor(certificate_sha256: {}, min_protocol: {})",
                certificate_sha256, min_protocol
            )
        }
        Value::PrivateSpool { destination, .. } => {
            format!("PrivateSpool(destination: {})", destination)
        }
        Value::UdpSocket { addr, .. } => format!("UdpSocket(addr: {})", addr),
        Value::Result { is_ok, value } => {
            if *is_ok {
                format!("Ok({})", format_debug_value(value))
            } else {
                format!("Err({})", format_debug_value(value))
            }
        }
        Value::Option { is_some, value } => {
            if *is_some {
                format!("Some({})", format_debug_value(value))
            } else {
                "None".to_string()
            }
        }
        Value::GeneratorDef(params, ..) => format!("GeneratorDef({:?})", params),
        Value::Generator { params, state } => {
            format!(
                "Generator({:?}, exhausted: {})",
                params,
                state.lock().unwrap_or_else(|p| p.into_inner()).exhausted
            )
        }
        Value::FindStream(_) => "FindStream".to_string(),
        Value::Iterator { source, .. } => format!("Iterator(source: {:?})", source),
        Value::Promise { cached_result, .. } => {
            let result = cached_result.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            match &*result {
                None => "Promise(Pending)".to_string(),
                Some(Ok(value)) => format!("Promise(Resolved: {})", format_debug_value(value)),
                Some(Err(err)) => format!("Promise(Rejected: {})", err),
            }
        }
        Value::TaskHandle { state } => {
            if state.is_cancelled() {
                "TaskHandle(Cancelled)".to_string()
            } else {
                "TaskHandle(Running)".to_string()
            }
        }
    }
}

/// Command-line argument parser
/// Represents an argument definition
#[derive(Debug, Clone)]
pub struct ArgumentDef {
    pub long_name: String,          // e.g., "--verbose"
    pub short_name: Option<String>, // e.g., "-v"
    pub arg_type: String,           // "bool", "string", "int", "float"
    pub required: bool,
    pub help: String,
    pub default: Option<String>,
}

/// Parse command-line arguments based on defined arguments
/// Returns a HashMap of argument names to values
pub fn parse_arguments(arg_defs: &[ArgumentDef], args: &[String]) -> Result<DictMap, String> {
    let mut result = DictMap::default();
    let mut i = 0;
    let mut positional_args: Vec<String> = Vec::new();

    // Track which arguments were found
    let mut found_args = std::collections::HashSet::new();

    while i < args.len() {
        let arg = &args[i];

        if arg.starts_with("--") || arg.starts_with('-') {
            // This is a flag or option
            let mut found = false;

            for def in arg_defs {
                let matches_long = arg == &def.long_name;
                let matches_short = def.short_name.as_ref().map_or(false, |s| arg == s);

                if matches_long || matches_short {
                    found = true;
                    let key = def.long_name.trim_start_matches("--").to_string();
                    found_args.insert(key.clone());

                    match def.arg_type.as_str() {
                        "bool" => {
                            // Flags don't consume next argument
                            result.insert(key.into(), Value::Bool(true));
                        }
                        "string" => {
                            // Consume next argument as string value
                            if i + 1 < args.len() {
                                i += 1;
                                result.insert(key.into(), Value::Str(Arc::new(args[i].clone())));
                            } else {
                                return Err(format!("Argument {} requires a value", def.long_name));
                            }
                        }
                        "int" => {
                            // Consume next argument and parse as int
                            if i + 1 < args.len() {
                                i += 1;
                                match args[i].parse::<i64>() {
                                    Ok(val) => {
                                        result.insert(key.into(), Value::Int(val));
                                    }
                                    Err(_) => {
                                        return Err(format!(
                                            "Argument {} requires an integer value, got: {}",
                                            def.long_name, args[i]
                                        ));
                                    }
                                }
                            } else {
                                return Err(format!("Argument {} requires a value", def.long_name));
                            }
                        }
                        "float" => {
                            // Consume next argument and parse as float
                            if i + 1 < args.len() {
                                i += 1;
                                match args[i].parse::<f64>() {
                                    Ok(val) => {
                                        result.insert(key.into(), Value::Float(val));
                                    }
                                    Err(_) => {
                                        return Err(format!(
                                            "Argument {} requires a float value, got: {}",
                                            def.long_name, args[i]
                                        ));
                                    }
                                }
                            } else {
                                return Err(format!("Argument {} requires a value", def.long_name));
                            }
                        }
                        _ => {
                            return Err(format!("Unknown argument type: {}", def.arg_type));
                        }
                    }
                    break;
                }
            }

            if !found {
                return Err(format!("Unknown argument: {}", arg));
            }
        } else {
            // Positional argument
            positional_args.push(arg.clone());
        }

        i += 1;
    }

    // Check for required arguments
    for def in arg_defs {
        let key = def.long_name.trim_start_matches("--").to_string();
        if def.required && !found_args.contains(&key) {
            return Err(format!("Required argument {} is missing", def.long_name));
        }

        // Apply defaults for missing optional arguments
        if !def.required && !found_args.contains(&key) {
            if let Some(default_val) = &def.default {
                let value = match def.arg_type.as_str() {
                    "bool" => Value::Bool(default_val == "true"),
                    "string" => Value::Str(Arc::new(default_val.clone())),
                    "int" => Value::Int(default_val.parse().unwrap_or(0)),
                    "float" => Value::Float(default_val.parse().unwrap_or(0.0)),
                    _ => Value::Str(Arc::new(default_val.clone())),
                };
                result.insert(key.into(), value);
            } else if def.arg_type == "bool" {
                // Bool flags default to false if not provided
                result.insert(key.into(), Value::Bool(false));
            } else {
                // For non-bool optional arguments without defaults, use Null
                result.insert(key.into(), Value::Null);
            }
        }
    }

    // Store positional arguments if any
    if !positional_args.is_empty() {
        result.insert(
            "_positional".into(),
            Value::Array(Arc::new(
                positional_args.into_iter().map(|s| Value::Str(Arc::new(s))).collect(),
            )),
        );
    }

    Ok(result)
}

/// Generate help text from argument definitions
pub fn generate_help(arg_defs: &[ArgumentDef], app_name: &str, description: &str) -> String {
    let mut help = format!("{}\n\n{}\n\nOptions:\n", app_name, description);

    for def in arg_defs {
        let mut line = String::new();

        // Short and long names
        if let Some(short) = &def.short_name {
            line.push_str(&format!("  {}, {}", short, def.long_name));
        } else {
            line.push_str(&format!("      {}", def.long_name));
        }

        // Type and required
        if def.arg_type != "bool" {
            line.push_str(&format!(" <{}>", def.arg_type));
        }
        if def.required {
            line.push_str(" (required)");
        }

        // Default value
        if let Some(default) = &def.default {
            line.push_str(&format!(" [default: {}]", default));
        }

        help.push_str(&line);
        help.push('\n');

        // Help text
        if !def.help.is_empty() {
            help.push_str(&format!("        {}\n", def.help));
        }
    }

    help
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "runtime-network")]
    use std::io::{Read, Write};
    #[cfg(feature = "runtime-network")]
    use std::net::TcpListener;
    use std::sync::Arc;

    #[cfg(feature = "runtime-network")]
    fn test_http_server(response: Vec<u8>) -> (String, thread::JoinHandle<Vec<u8>>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("test listener should bind");
        let address = listener.local_addr().expect("test listener should have an address");
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("test request should connect");
            let mut received = Vec::new();
            let mut header_end = None;
            let mut content_length = 0_usize;
            loop {
                let mut buffer = [0_u8; 8192];
                let count = stream.read(&mut buffer).expect("test request should read");
                if count == 0 {
                    break;
                }
                received.extend_from_slice(&buffer[..count]);
                if header_end.is_none() {
                    if let Some(position) =
                        received.windows(4).position(|window| window == b"\r\n\r\n")
                    {
                        header_end = Some(position + 4);
                        let headers = String::from_utf8_lossy(&received[..position + 4]);
                        for line in headers.lines() {
                            if let Some(value) =
                                line.to_ascii_lowercase().strip_prefix("content-length:")
                            {
                                content_length =
                                    value.trim().parse().expect("content length should parse");
                            }
                        }
                    }
                }
                if let Some(end) = header_end {
                    if received.len() >= end + content_length {
                        break;
                    }
                }
            }
            stream.write_all(&response).expect("test response should write");
            received
        });
        (format!("http://{}", address), handle)
    }

    #[test]
    fn positional_csv_accepts_a_utf8_signature_before_a_quoted_field() {
        let result = parse_csv_rows("\u{feff}\"first,field\",second").unwrap();
        let json = to_json(&result).unwrap();
        assert_eq!(json, r#"[["first,field","second"]]"#);
        assert_eq!(
            parse_csv_rows("\u{feff}plain\"invalid").unwrap_err(),
            "CSV invalid quoting at byte 8"
        );
    }

    #[test]
    #[cfg(feature = "runtime-network")]
    fn test_http_download_file_streams_and_rejects_oversize_response() {
        let _guard = crate::network_policy::test_env_lock()
            .lock()
            .expect("HTTP test environment lock should not be poisoned");
        let payload = vec![0x5a; 150_000];
        let response = [
            format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                payload.len()
            )
            .into_bytes(),
            payload.clone(),
        ]
        .concat();
        let (url, server) = test_http_server(response);
        let path = env::temp_dir().join(format!("kujo-http-download-{}.bin", Uuid::new_v4()));
        let result = http_download_file(
            &url,
            &path.to_string_lossy(),
            Vec::new(),
            200_000,
            false,
            network_policy::default_http_timeout(),
            false,
            false,
            true,
        )
        .expect("download should succeed");
        assert!(
            matches!(result.get("bytes"), Some(Value::Int(value)) if *value == payload.len() as i64)
        );
        assert_eq!(fs::read(&path).expect("download should exist"), payload);
        #[cfg(unix)]
        assert_eq!(
            fs::metadata(&path).expect("download metadata should exist").permissions().mode()
                & 0o777,
            0o600
        );
        server.join().expect("test server should finish");
        fs::remove_file(path).expect("download should clean up");

        let payload = vec![0x42; 32];
        let response = [
            b"HTTP/1.1 200 OK\r\nContent-Length: 32\r\nConnection: close\r\n\r\n".as_slice(),
            payload.as_slice(),
        ]
        .concat();
        let (url, server) = test_http_server(response);
        let path = env::temp_dir().join(format!("kujo-http-download-{}.bin", Uuid::new_v4()));
        let error = http_download_file(
            &url,
            &path.to_string_lossy(),
            Vec::new(),
            16,
            false,
            network_policy::default_http_timeout(),
            false,
            false,
            true,
        )
        .expect_err("oversize download should fail");
        assert!(error.contains("exceeds max_bytes"), "unexpected oversize download error: {error}");
        assert!(!path.exists());
        server.join().expect("test server should finish");
    }

    #[test]
    #[cfg(feature = "runtime-network")]
    fn test_http_upload_file_streams_exact_binary_body() {
        let _guard = crate::network_policy::test_env_lock()
            .lock()
            .expect("HTTP test environment lock should not be poisoned");
        let input = env::temp_dir().join(format!("kujo-http-upload-{}.bin", Uuid::new_v4()));
        let payload = (0..180_000).map(|index| (index % 251) as u8).collect::<Vec<_>>();
        fs::write(&input, &payload).expect("upload fixture should write");
        let response =
            b"HTTP/1.1 201 Created\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK".to_vec();
        let (url, server) = test_http_server(response);
        let result = http_upload_file(
            &url,
            &input.to_string_lossy(),
            "PUT",
            vec![("Content-Type".to_string(), "application/octet-stream".to_string())],
            1024,
            network_policy::default_http_timeout(),
            false,
            false,
            true,
        )
        .expect("upload should succeed");
        assert!(matches!(result.get("status"), Some(Value::Int(201))));
        assert!(
            matches!(result.get("uploaded_bytes"), Some(Value::Int(value)) if *value == payload.len() as i64)
        );
        let request = server.join().expect("test server should finish");
        let body_start = request
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("request should have headers")
            + 4;
        assert_eq!(&request[body_start..], payload.as_slice());
        fs::remove_file(input).expect("upload fixture should clean up");
    }

    #[test]
    fn test_math_functions() {
        assert_eq!(abs(-5.0), 5.0);
        assert_eq!(abs(3.0), 3.0);
        assert_eq!(floor(3.7), 3.0);
        assert_eq!(ceil(3.2), 4.0);
        assert_eq!(round(3.5), 4.0);
        assert_eq!(min(5.0, 3.0), 3.0);
        assert_eq!(max(5.0, 3.0), 5.0);
    }

    #[test]
    fn test_string_functions() {
        assert_eq!(str_len("hello"), 5.0);
        assert_eq!(str_len("Free Tools → Plan"), 17.0);
        assert_eq!(count_chars("Free Tools → Plan"), 17);
        assert_eq!(count_chars(""), 0);
        assert_eq!(substring("hello", 1.0, 4.0), "ell");
        assert_eq!(to_upper("hello"), "HELLO");
        assert_eq!(to_lower("HELLO"), "hello");
        assert_eq!(trim("  hello  "), "hello");
        assert!(contains("hello world", "world"));
        assert!(!contains("hello", "xyz"));
        assert_eq!(replace("hello world", "world", "rust"), "hello rust");

        // New string functions
        assert!(starts_with("hello world", "hello"));
        assert!(!starts_with("hello world", "world"));
        assert!(ends_with("test.kujo", ".kujo"));
        assert!(!ends_with("test.kujo", ".py"));
        assert_eq!(index_of("hello", "ll"), 2.0);
        assert_eq!(index_of("a→b", "b"), 2.0);
        assert_eq!(index_of("hello", "xyz"), -1.0);
        assert_eq!(repeat("ha", 3.0), "hahaha");
        assert_eq!(split("a,b,c", ","), vec!["a", "b", "c"]);
        assert_eq!(join(&["a".to_string(), "b".to_string(), "c".to_string()], ","), "a,b,c");
    }

    #[test]
    fn test_range_rejects_non_finite_and_oversized_sequences_without_overflowing() {
        assert!(matches!(
            range(&[Value::Float(f64::NAN)]),
            Err(message) if message.contains("finite numeric")
        ));
        assert!(matches!(
            range(&[Value::Int(0), Value::Int(runtime_limits::MAX_GENERATED_SEQUENCE_ITEMS as i64 + 1)]),
            Err(message) if message.contains("exceeding maximum generated sequence length")
        ));
        let near_max = range(&[Value::Int(i64::MAX - 1), Value::Int(i64::MAX), Value::Int(2)])
            .expect("single-item edge range should not overflow after final item");
        assert!(matches!(near_max.as_slice(), [Value::Int(value)] if *value == i64::MAX - 1));
        let descending = range(&[Value::Int(5), Value::Int(0), Value::Int(-2)]).unwrap();
        let ints: Vec<i64> = descending
            .iter()
            .map(|value| match value {
                Value::Int(n) => *n,
                other => panic!("expected integer range value, got {:?}", other),
            })
            .collect();
        assert_eq!(ints, vec![5, 3, 1]);
    }

    #[test]
    fn test_to_json_fixed_dict_serializes_successfully() {
        let value = Value::FixedDict {
            keys: Arc::new(vec![Arc::<str>::from("title"), Arc::<str>::from("count")]),
            values: vec![Value::Str(Arc::new("Kujo".to_string())), Value::Int(2)].into(),
        };

        let encoded = to_json(&value).expect("FixedDict should serialize to JSON");
        let decoded: serde_json::Value =
            serde_json::from_str(&encoded).expect("Serialized JSON should parse");

        assert_eq!(decoded["title"], serde_json::Value::String("Kujo".to_string()));
        assert_eq!(decoded["count"], serde_json::Value::Number(2.into()));
    }

    #[test]
    fn test_to_json_redacts_secret_values() {
        let mut inner = DictMap::default();
        inner.insert("api_key".into(), Value::Secret(Arc::new("sk-test-secret".to_string())));
        let value = Value::Dict(Arc::new(inner));

        let encoded = to_json(&value).expect("Secret values should serialize redacted");
        let decoded: serde_json::Value =
            serde_json::from_str(&encoded).expect("Serialized JSON should parse");

        assert_eq!(decoded["api_key"], serde_json::Value::String("***".to_string()));
        assert!(!encoded.contains("sk-test-secret"));
    }

    #[test]
    fn test_to_json_array_does_not_duplicate_entries() {
        let value = Value::Array(Arc::new(vec![Value::Int(1), Value::Int(2), Value::Int(3)]));

        let encoded = to_json(&value).expect("Array should serialize to JSON");
        let decoded: serde_json::Value =
            serde_json::from_str(&encoded).expect("Serialized JSON should parse");

        let items = decoded.as_array().expect("Decoded array JSON should contain an array root");
        assert_eq!(items.len(), 3);
        assert_eq!(items[0], serde_json::Value::Number(1.into()));
        assert_eq!(items[1], serde_json::Value::Number(2.into()));
        assert_eq!(items[2], serde_json::Value::Number(3.into()));
    }

    #[test]
    fn test_to_json_pretty_includes_newlines_and_indentation() {
        let value = Value::Array(Arc::new(vec![Value::Int(1), Value::Int(2)]));

        let encoded = to_json_pretty(&value).expect("Array should serialize to pretty JSON");
        assert!(encoded.contains('\n'));
        assert!(encoded.contains("  1"));

        let decoded: serde_json::Value =
            serde_json::from_str(&encoded).expect("Pretty JSON should parse");
        assert_eq!(decoded, serde_json::json!([1, 2]));
    }

    #[test]
    fn test_json_roundtrip_array_of_objects_preserves_cardinality() {
        let raw = r#"{"items":[{"id":1},{"id":2}],"ok":true}"#;
        let parsed = parse_json(raw).expect("Input JSON should parse");
        let encoded = to_json(&parsed).expect("Roundtrip JSON should serialize");
        let decoded: serde_json::Value =
            serde_json::from_str(&encoded).expect("Roundtrip JSON output should parse");

        let items =
            decoded["items"].as_array().expect("items should remain an array after roundtrip");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["id"], serde_json::Value::Number(1.into()));
        assert_eq!(items[1]["id"], serde_json::Value::Number(2.into()));
    }

    #[test]
    fn clock_unix_seconds_keep_fractions_on_both_sides_of_epoch() {
        for (millis, expected) in [(125, 0.125), (-125, -0.125), (1500, 1.5), (-1500, -1.5)] {
            let timestamp = jiff::Timestamp::from_millisecond(millis).unwrap();
            assert_eq!(timestamp_seconds(timestamp), expected);
        }
    }

    #[test]
    fn test_format_date_rejects_non_finite_timestamp_without_panicking() {
        let formatted = format_date(f64::NAN, "YYYY-MM-DD");
        assert_eq!(formatted, "Invalid timestamp: value must be a finite number");
    }

    #[test]
    fn test_format_date_rejects_out_of_range_timestamp_without_panicking() {
        let formatted = format_date(i64::MAX as f64, "YYYY-MM-DD");
        assert_eq!(formatted, "Invalid timestamp: value is out of supported range");
    }

    #[test]
    fn test_format_date_tz_applies_iana_daylight_saving_rules() {
        let summer = format_date_tz(1_719_835_200.0, "YYYY-MM-DD HH:mm", "America/Detroit")
            .expect("valid summer timestamp and time zone");
        let winter = format_date_tz(1_704_110_400.0, "YYYY-MM-DD HH:mm", "America/Detroit")
            .expect("valid winter timestamp and time zone");
        assert_eq!(summer, "2024-07-01 08:00");
        assert_eq!(winter, "2024-01-01 07:00");
    }

    #[test]
    fn test_format_date_tz_rejects_invalid_zone() {
        let error = format_date_tz(0.0, "YYYY-MM-DD", "Mars/Olympus")
            .expect_err("invalid time zone must fail");
        assert!(error.contains("Invalid time zone"));
        assert!(format_date_tz(0.0, "YYYY-MM-DD", "america/detroit").is_err());
    }

    #[test]
    fn test_format_date_tz_preserves_all_bundled_zones() {
        let epochs = [
            -8_000_000_000_000,
            -2_208_988_800,
            -85_190_400,
            0,
            946_684_800,
            1_704_110_400,
            1_719_835_200,
            2_147_483_647,
            316_516_291_200,
            8_000_000_000_000,
        ];
        let format = "ddd YYYY-MM-DD HH:mm:ss";
        for name in tzdb::TZ_NAMES {
            let old = tzdb::tz_by_name(name).unwrap();
            for epoch in epochs {
                let expected = old
                    .find_local_time_type(epoch)
                    .map_err(|_| INVALID_DATE_RANGE.to_string())
                    .and_then(|kind| {
                        UtcDateTime::from_unix_timestamp(epoch + i64::from(kind.ut_offset()))
                            .map(|date| format_date_tokens(date, format))
                            .map_err(|_| INVALID_DATE_RANGE.to_string())
                    });
                assert_eq!(
                    format_date_tz(epoch as f64, format, name),
                    expected,
                    "{name} at {epoch}"
                );
            }
        }
    }

    #[test]
    fn test_parse_datetime_normalizes_offsets() {
        let local = parse_datetime("2026-09-16T09:30:00-04:00").expect("valid RFC 3339");
        let utc = parse_datetime("2026-09-16T13:30:00Z").expect("valid RFC 3339");
        assert_eq!(local, utc);
    }

    #[test]
    fn test_datetime_keeps_extended_years_and_unix_millisecond_precision() {
        let extended = parse_date("+12000-01-02", "YYYY-MM-DD").unwrap();
        assert_eq!(format_date(extended, "ddd YYYY-MM-DD"), "Sun +12000-01-02");
        assert_eq!(format_date_tz(extended, "YYYY-MM-DD", "UTC").unwrap(), "+12000-01-02");
        assert_eq!(format_date(-0.9, "YYYY-MM-DD HH:mm:ss"), "1970-01-01 00:00:00");
        assert_eq!(parse_datetime("1969-12-31T23:59:59.999999Z").unwrap(), -0.001);
        assert_eq!(parse_datetime("2016-12-31T23:59:60.250Z").unwrap(), 1_483_228_800.250);
        assert_eq!(parse_datetime("2016-12-31T18:59:60.250-05:00").unwrap(), 1_483_228_800.250);
    }

    #[test]
    fn test_parse_date_keeps_the_civil_component_grammar() {
        assert_eq!(parse_date(" 1970- 1- 2", "YYYY-MM-DD").unwrap(), 86_400.0);
        for invalid in ["12000-01-02", "1970-+1-1", "1970-001-001", "1900-02-29"] {
            assert!(parse_date(invalid, "YYYY-MM-DD").is_err(), "{invalid}");
        }
    }

    #[test]
    fn test_parse_datetime_rejects_missing_offset() {
        let error = parse_datetime("2026-09-16T09:30:00").expect_err("offset is required");
        assert!(error.contains("not RFC 3339"));
    }

    #[test]
    fn test_safe_duration_since_unix_epoch_clamps_pre_epoch_values_to_zero() {
        let pre_epoch = UNIX_EPOCH
            .checked_sub(Duration::from_secs(1))
            .expect("pre-epoch test timestamp should be constructible");
        let duration = safe_duration_since_unix_epoch(pre_epoch);
        assert_eq!(duration, Duration::ZERO);
    }

    #[test]
    fn test_safe_duration_since_unix_epoch_returns_positive_duration_for_post_epoch() {
        let post_epoch = UNIX_EPOCH + Duration::from_secs(42);
        let duration = safe_duration_since_unix_epoch(post_epoch);
        assert_eq!(duration, Duration::from_secs(42));
    }
}

#[cfg(test)]
mod regex_cache_regressions {
    use super::*;

    #[test]
    fn cached_patterns_preserve_inputs_flags_replacements_and_invalid_behavior() {
        for _ in 0..3 {
            assert!(regex_match("CAFÉ", "(?i)café"));
            assert!(!regex_match("CAFÉ", "café"));
            assert_eq!(regex_find_all("a12 b34", "[0-9]+"), vec!["12", "34"]);
            assert_eq!(regex_replace("a1", "([0-9])", "$1$1"), "a11");
            assert_eq!(regex_replace("b2", "([0-9])", "X"), "bX");
            assert_eq!(regex_split("a,b", ","), vec!["a", "b"]);
            assert!(!regex_match("a", "["));
            assert!(regex_find_all("a", "[").is_empty());
            assert_eq!(regex_replace("a", "[", "X"), "a");
            assert_eq!(regex_split("a", "["), vec!["a"]);
        }
        let large = "a".repeat(REGEX_CACHE_MAX_KEY_BYTES + 1);
        assert!(regex_match(&large, &large));
        let entries = REGEX_CACHE.get().unwrap().lock().unwrap();
        assert!(entries.len() <= REGEX_CACHE_CAPACITY);
        assert!(entries.iter().all(|(pattern, _)| pattern.len() <= REGEX_CACHE_MAX_KEY_BYTES));
    }

    #[test]
    fn concurrent_pattern_churn_preserves_results() {
        std::thread::scope(|scope| {
            for worker in 0..4 {
                scope.spawn(move || {
                    for index in 0..64 {
                        let text = format!("worker-{worker}-{index}");
                        let pattern = format!("^{text}$");
                        assert!(regex_match(&text, &pattern));
                        assert!(!regex_match("different", &pattern));
                    }
                });
            }
        });
    }
}

#[cfg(test)]
mod regex_working_set_tests {
    use super::*;
    #[test]
    fn repeated_pattern_working_set_reuses_compiled_programs_and_stays_bounded() {
        let cache = Mutex::new(RegexCache::new());
        let patterns: Vec<_> = (0..24).map(|i| format!("^item-{i}$")).collect();
        let first: Vec<_> = patterns.iter().map(|p| cached_regex_in(p, &cache).unwrap()).collect();
        for _ in 0..3 {
            for (pattern, original) in patterns.iter().zip(&first) {
                assert!(
                    Arc::ptr_eq(original, &cached_regex_in(pattern, &cache).unwrap()),
                    "working set was recompiled"
                );
            }
        }
        for i in 0..64 {
            cached_regex_in(&format!("churn-{i}"), &cache);
        }
        assert_eq!(cache.lock().unwrap().len(), REGEX_CACHE_CAPACITY);
    }
}

#[cfg(test)]
mod base64_tests {
    use super::*;

    #[test]
    fn simd_matches_standard_including_padding_and_errors() {
        let data: Vec<u8> = (0..4099).map(|i| (i * 157) as u8).collect();
        for n in (0..260).chain(4094..4099) {
            let bytes = &data[1..=n];
            let encoded = general_purpose::STANDARD.encode(bytes);
            assert_eq!(encode_base64(bytes), encoded);
            assert_eq!(decode_base64(&encoded).unwrap(), bytes);
            if n == 0 {
                continue;
            }
            for suffix in ["!", " ", "=", "é", "AB==", "AAB=", "====", "_AAA", "AA\nA"] {
                let bad = format!("{}{suffix}", &encoded[..encoded.len() - 4]);
                assert_eq!(
                    decode_base64(&bad),
                    general_purpose::STANDARD
                        .decode(&bad)
                        .map_err(|e| format!("Base64 decode error: {e}"))
                );
            }
            for i in [0, encoded.len() / 2, encoded.len() - 1] {
                let mut bad = encoded.clone();
                bad.replace_range(i..i + 1, "!");
                assert!(decode_base64(&bad).is_err());
            }
        }
    }
}
