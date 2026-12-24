//! Experimental standalone compiler. No user program is run during compilation.
mod elf;
mod ir;
mod lower;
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

type Failure = (String, CliExitCode);

pub(super) fn compile(parsed: &ParseOutput, filename: &str, output: &Path) -> Result<(), Failure> {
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
    let ir = lower::translate(&parsed.stmts, &position).map_err(diagnostic)?;
    // Apply the same lexical checks as 'kujo check' after excluding imports
    // and unsupported effects. Discard the chunk without constructing a VM.
    // Avoid optimizing discarded bytecode or emitting debug optimizer stats.
    compiler::Compiler::new()
        .compile_with_optimization(&parsed.stmts, false)
        .map_err(diagnostic)?;
    ir.check_effects().map_err(diagnostic)?;
    let bytes = x64::emit(&ir).map_err(|e| {
        if e.contains("limit exceeded") {
            diagnostic(e)
        } else {
            (e, CliExitCode::InternalError)
        }
    })?;
    publish(output, &bytes, |file| file.write_all(&bytes))
        .map_err(|e| (format!("{}: {e}", output.display()), CliExitCode::IoError))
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
