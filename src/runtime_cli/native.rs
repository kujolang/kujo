//! Experimental standalone compiler. No user program is run during compilation.
mod elf;
mod ir;
mod limits;
mod lower;
mod verify;
mod x64;
use super::CliExitCode;
use crate::{
    compiler,
    parser::{AstNodeSpanKind, ParseOutput},
};
use std::{
    cell::Cell,
    io::{self, Read, Seek, Write},
    path::Path,
};

/// Build-time policy for the resulting executable. The compiler always needs
/// to read its specified source and create a new output file.
#[derive(clap::Args)]
pub(super) struct EffectArgs {
    /// Deny executable stdin and stdout unless individually granted.
    #[arg(long)]
    untrusted: bool,
    /// Permit bounded reads from descriptor 0. Implies restricted mode.
    #[arg(long)]
    allow_stdin: bool,
    /// Permit writes to descriptor 1. Implies restricted mode.
    #[arg(long)]
    allow_stdout: bool,
}

impl EffectArgs {
    fn policy(&self) -> Policy {
        if self.untrusted || self.allow_stdin || self.allow_stdout {
            Policy { stdin: self.allow_stdin, stdout: self.allow_stdout }
        } else {
            Policy::TRUSTED
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Policy {
    stdin: bool,
    stdout: bool,
}
impl Policy {
    const TRUSTED: Self = Self { stdin: true, stdout: true };

    fn require(self, effect: Effect) -> Result<(), String> {
        match effect {
            Effect::Read if !self.stdin => {
                Err("native capability denied: stdin (requires --allow-stdin)".into())
            }
            Effect::Write if !self.stdout => {
                Err("native capability denied: stdout (requires --allow-stdout)".into())
            }
            _ => Ok(()),
        }
    }
}
enum Effect {
    Read,
    Write,
}

type Failure = (String, CliExitCode);

pub(super) fn compile(
    parsed: &ParseOutput,
    filename: &str,
    output: &Path,
    batch: bool,
    effects: EffectArgs,
    stats: bool,
) -> Result<(), Failure> {
    // Parser spans are emitted in postorder. Retain the outer statement
    // for each diagnostic, including the call site of an inlined function.
    let mut starts = Vec::new();
    let mut before = usize::MAX;
    for node in parsed.ast_spans.iter().rev() {
        if node.kind == AstNodeSpanKind::Statement && node.span.end_byte <= before {
            starts.push(&node.span.start);
            before = node.span.start_byte;
        }
    }
    starts.reverse();
    let position = Cell::new(0);
    let diagnostic = |e: String| {
        let (line, column) = starts.get(position.get()).map_or((1, 1), |s| (s.line, s.column));
        (format!("{filename}:{line}:{column}: {e}"), CliExitCode::RuntimeError)
    };
    let ir = lower::translate_profile(&parsed.stmts, &position, effects.policy(), true, batch)
        .map_err(diagnostic)?;
    // Apply the same lexical checks as 'kujo check' after excluding imports
    // and unsupported effects. Discard the chunk without constructing a VM.
    // Avoid optimizing discarded bytecode or emitting debug optimizer stats.
    compiler::Compiler::new()
        .compile_with_optimization(&parsed.stmts, false)
        .map_err(diagnostic)?;
    let (bytes, spill_bytes) = x64::emit(&ir).map_err(|e| {
        if e.contains("limit exceeded") {
            diagnostic(e)
        } else {
            (e, CliExitCode::InternalError)
        }
    })?;
    publish(output, &bytes, |file| file.write_all(&bytes))
        .map_err(|e| (format!("{}: {e}", output.display()), CliExitCode::IoError))?;
    if stats {
        let header = elf::HEADER;
        let literals = ir.data.len();
        let total = bytes.len();
        let code = total - header - literals;
        println!("header_bytes={header} code_bytes={code} literal_bytes={literals} total_bytes={total} spill_bytes={spill_bytes}");
    }
    Ok(())
}

fn publish(
    output: &Path,
    expected: &[u8],
    write: impl FnOnce(&mut std::fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let parent = output.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut staged = tempfile::NamedTempFile::new_in(parent)?;
    let file = staged.as_file_mut();
    write(file)?;
    file.rewind()?;
    let mut actual = Vec::new();
    file.read_to_end(&mut actual)?;
    if actual != expected || !elf::valid(&actual) {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid staged ELF"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o700))?;
    }
    file.sync_all()?;
    staged.persist_noclobber(output).map_err(|e| e.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expansion_and_storage_limits() {
        let check = |source: &str| {
            let tokens = crate::lexer::tokenize_with_file(source, None).unwrap();
            let parsed = crate::parser::Parser::new(tokens).parse_with_diagnostics();
            assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
            lower::translate(&parsed.stmts, &Cell::new(0), Policy::TRUSTED, true).map(|_| ())
        };
        for depth in [31, 32, 33] {
            let mut source = String::from("func f0() { return 1 }\n");
            for i in 1..depth {
                source.push_str(&format!("func f{i}() {{ return f{}() }}\n", i - 1));
            }
            source.push_str(&format!("let n := f{}()\n", depth - 1));
            let result = check(&source);
            assert_eq!(result.is_ok(), depth <= 32, "{result:?}");
        }
        for n in [65534, 65535, 65536] {
            let mut source = String::from("let a := read_stdin(65535)\nlet b := read_stdin(65535)\nlet c := read_stdin(65535)\n");
            source.push_str(&format!("let d := read_stdin({n})\n"));
            let result = check(&source);
            assert_eq!(result.is_ok(), n <= 65535, "{result:?}");
        }
    }

    #[test]
    fn aborts_before_publication() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out");
        let bytes = elf::image(&[0xcc], &[]);
        for kind in [io::ErrorKind::Interrupted, io::ErrorKind::PermissionDenied] {
            let err = publish(&path, &bytes, |f| {
                f.write_all(&bytes[..8])?;
                Err(kind.into())
            })
            .unwrap_err();
            assert_eq!(err.kind(), kind);
        }
        assert!(publish(&path, &bytes, |f| f.write_all(&bytes[..8])).is_err());
        assert!(publish(&path, b"bad", |f| f.write_all(b"bad")).is_err());
        assert_eq!(dir.path().read_dir().unwrap().count(), 0);
    }
}

#[cfg(all(test, target_os = "linux", target_arch = "x86_64"))]
mod execution {
    use super::*;
    use std::{
        os::unix::fs::PermissionsExt,
        process::{Command, Stdio},
    };

    fn compare(source: &str, input: &[u8], expected: &[u8], status: i32, short_write: bool) {
        let tokens = crate::lexer::tokenize_with_file(source, None).unwrap();
        let parsed = crate::parser::Parser::new(tokens).parse_with_diagnostics();
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        let dir = tempfile::tempdir().unwrap();
        for optimized in [false, true] {
            let ir =
                lower::translate(&parsed.stmts, &Cell::new(0), Policy::TRUSTED, optimized).unwrap();
            let (bytes, _) = x64::emit(&ir).unwrap();
            let file = dir.path().join(format!("case-{optimized}"));
            publish(&file, &bytes, |f| f.write_all(&bytes)).unwrap();
            assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o700);
            let mut cmd = if short_write {
                // The first write stops at 1024 bytes. With SIGXFSZ ignored the
                // next write returns EFBIG, exercising the real retry path.
                let mut shell = Command::new("/bin/bash");
                shell.args(["-c", "trap '' XFSZ; ulimit -f 1; exec \"$1\"", "case"]).arg(&file);
                shell.stdout(std::fs::File::create(dir.path().join("output")).unwrap());
                shell
            } else {
                let mut direct = Command::new(&file);
                direct.stdout(Stdio::piped());
                direct
            };
            let mut child = cmd.stdin(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
            child.stdin.take().unwrap().write_all(input).unwrap();
            let out = child.wait_with_output().unwrap();
            assert_eq!(out.status.code(), Some(status), "optimized={optimized}: {out:?}");
            assert!(out.stderr.is_empty());
            let actual = if short_write {
                std::fs::read(dir.path().join("output")).unwrap()
            } else {
                out.stdout
            };
            assert_eq!(actual, expected, "optimized={optimized}");
        }
    }

    #[test]
    fn optimized_and_reference_paths_agree() {
        let read = include_str!("../../tests/fixtures/native/input.kujo");
        compare(read, "café".as_bytes(), b"26\n", 0, false);
        compare(read, b"skip", b"skipped\n", 0, false);
        compare(read, &[0xff], b"", 4, false);
        compare(read, &[0; 257], b"", 4, false);
        compare(
            include_str!("../../tests/fixtures/native/pressure.kujo"),
            b"",
            b"91\n171\n12\ntrue\ntrue\ntrue\n-9223372036854775808\n9223372036854775807\nx\n",
            0,
            false,
        );
        compare("print(\"\")\nprint(\"ok\")", b"", b"\nok\n", 0, false);
        compare("print(1)\nlet unused := 9223372036854775807 + 1\nprint(2)", b"", b"1\n", 4, false);
        compare("mut n := 1\nlet old := n\nn = 7\nprint(old)\nprint(n)", b"", b"1\n7\n", 0, false);
        compare("print(read_stdin(4096))", &[b'x'; 2048], &[b'x'; 1024], 4, true);
    }
}
