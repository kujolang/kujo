use std::{env, path::PathBuf};

fn main() {
    cache_abi();
    delay_macos_frameworks();
    println!("cargo:rustc-check-cfg=cfg(kujo_data)");
    // The standalone data profile must never narrow a normal or all-features build.
    println!("cargo:rerun-if-env-changed=KUJO_DATA_PROFILE");
    if env::var("KUJO_DATA_PROFILE").as_deref() == Ok("1")
        && env::var_os("CARGO_FEATURE_DATA_RUNNER").is_some()
        && !env::vars_os()
            .any(|(key, _)| key.to_string_lossy().starts_with("CARGO_FEATURE_RUNTIME_"))
    {
        println!("cargo:rustc-cfg=kujo_data");
    }
    println!("cargo:rerun-if-changed=src/cli_entry.ld");
    if env::var("TARGET").as_deref() == Ok("x86_64-unknown-linux-gnu")
        && env::var("PROFILE").as_deref() == Ok("release")
    {
        let script =
            PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("src/cli_entry.ld");
        for bin in ["kujo", "kujo-run", "kujo-data", "kujo-bytecode"] {
            println!("cargo:rustc-link-arg-bin={bin}=-T{}", script.display());
        }
    }
}

fn cache_abi() {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    for path in [
        "Cargo.toml",
        "Cargo.lock",
        "src/lexer.rs",
        "src/parser.rs",
        "src/ast.rs",
        "src/compiler.rs",
        "src/optimizer.rs",
        "src/bytecode.rs",
        "src/vm.rs",
        "src/module.rs",
        "src/runtime_cli/artifact.rs",
        "src/runtime_cli/cache/mod.rs",
        "src/runtime_cli/cache/unix.rs",
        "src/runtime_cli/cache/codec.rs",
        "src/runtime_cli/cache/verify.rs",
    ] {
        println!("cargo:rerun-if-changed={path}");
        let bytes = std::fs::read(path).unwrap_or_else(|_| panic!("missing ABI input {path}"));
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    let mut flags: Vec<_> = env::vars_os()
        .filter_map(|(k, v)| {
            let name = k.to_str()?;
            (name.starts_with("CARGO_FEATURE_")
                || matches!(
                    name,
                    "TARGET" | "PROFILE" | "CARGO_ENCODED_RUSTFLAGS" | "KUJO_DIRECT_RUNTIME"
                ))
            .then_some((k, v))
        })
        .collect();
    flags.sort_unstable();
    let features = flags
        .iter()
        .filter_map(|(k, _)| k.to_str()?.strip_prefix("CARGO_FEATURE_"))
        .collect::<Vec<_>>();
    println!("cargo:rustc-env=KUJO_ARTIFACT_FEATURES={}", features.join(","));
    for (k, v) in flags {
        hash.update(k.as_encoded_bytes());
        hash.update([0]);
        hash.update(v.as_encoded_bytes());
        hash.update([0]);
    }
    println!("cargo:rustc-env=KUJO_CACHE_ABI={:x}", hash.finalize());
}

// Probe the native driver rather than requiring a particular Xcode version.
// Older dyld versions retain normal eager initialization.
fn delay_macos_frameworks() {
    use std::{fs, process::Command};
    println!("cargo:rerun-if-env-changed=KUJO_EAGER_FRAMEWORKS");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos")
        || env::var_os("HOST") != env::var_os("TARGET")
        || env::var_os("CARGO_FEATURE_RUNTIME_NETWORK").is_none()
        || env::var_os("KUJO_EAGER_FRAMEWORKS").is_some()
    {
        return;
    }
    const FLAGS: &str = "-Wl,-delay_framework,CoreFoundation,-delay_framework,Security,-delay_framework,SystemConfiguration";
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let source = dir.join("framework_probe.c");
    let bin = dir.join("framework_probe");
    if fs::write(&source, "int main(void) { return 0; }\n").is_err() {
        return;
    }
    let supported = Command::new(env::var_os("RUSTC_LINKER").unwrap_or_else(|| "cc".into()))
        .arg(&source)
        .arg(FLAGS)
        .arg("-o")
        .arg(&bin)
        .output()
        .is_ok_and(|out| out.status.success());
    let _ = fs::remove_file(source);
    let _ = fs::remove_file(bin);
    if supported {
        println!("cargo:rustc-link-arg-bin=kujo={FLAGS}");
    }
}
