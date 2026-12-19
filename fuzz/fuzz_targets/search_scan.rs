#![no_main]

use std::io::{BufReader, Cursor};
use std::ops::ControlFlow;

use kujo::search::{scan, Matcher, PatternOptions, RegexEngine, ScanOptions};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let [flags, split, size, rest @ ..] = data else { return };
    if rest.len() > 16 * 1024 {
        return;
    }
    let (pattern, bytes) = rest.split_at(usize::from(*split).min(rest.len()));
    let Ok(pattern) = std::str::from_utf8(pattern) else { return };
    let terminator = if flags & 1 == 0 { b'\n' } else { 0 };
    let pattern_options = PatternOptions {
        fixed: flags & 2 != 0,
        multiline: flags & 4 != 0,
        crlf: flags & 8 != 0 && terminator == b'\n',
        ..PatternOptions::default()
    };
    let Ok(matcher) = Matcher::compile_with_engine(
        &[pattern.to_owned()],
        &pattern_options,
        RegexEngine::Default,
        terminator,
    ) else {
        return;
    };
    let options = ScanOptions {
        terminator,
        invert: flags & 16 != 0,
        crlf: pattern_options.crlf,
        max_submatches_per_record: Some(32_768),
        ..ScanOptions::default()
    };
    let mut remaining = bytes;
    let mut expected_matches = Vec::new();
    let outcome = scan(
        BufReader::with_capacity(usize::from(*size) + 1, Cursor::new(bytes)),
        &matcher,
        &options,
        |record| {
            assert!(remaining.starts_with(record.bytes));
            remaining = &remaining[record.bytes.len()..];
            for span in record.matches {
                assert!(span.start <= span.end && span.end <= record.bytes.len());
            }
            if record.selected {
                expected_matches.push((record.offset, record.line, record.matches.to_vec()));
            }
            Ok(ControlFlow::Continue(()))
        },
    );
    if let Ok(outcome) = outcome {
        assert!(remaining.is_empty());
        assert_eq!(outcome.bytes as usize, bytes.len());

        let mut filtered_matches = Vec::new();
        let filtered = scan(
            BufReader::with_capacity(usize::from(*size) + 1, Cursor::new(bytes)),
            &matcher,
            &ScanOptions { skip_unmatched_records: true, ..options },
            |record| {
                if record.selected {
                    filtered_matches.push((record.offset, record.line, record.matches.to_vec()));
                }
                Ok(ControlFlow::Continue(()))
            },
        )
        .unwrap();
        assert_eq!(outcome, filtered);
        assert_eq!(expected_matches, filtered_matches);
    }
});
