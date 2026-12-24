use std::{env, path::PathBuf, process::Command};

fn main() {
    cache_abi();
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
    println!("cargo:rustc-check-cfg=cfg(kujo_lazy_pdf)");
    println!("cargo:rustc-check-cfg=cfg(kujo_pdf_image)");
    println!("cargo:rerun-if-changed=src/cli_entry.ld");
    println!("cargo:rerun-if-env-changed=KUJO_BYTECODE_LAYOUT");
    if env::var("TARGET").as_deref() == Ok("x86_64-unknown-linux-gnu")
        && env::var("PROFILE").as_deref() == Ok("release")
    {
        // Pass the script as a separate linker argument so paths containing
        // spaces and commas do not get split by the compiler driver.
        let script = std::path::PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
            .join("src/cli_entry.ld");
        if env::var_os("CARGO_FEATURE_RUNTIME_NETWORK").is_some()
            && env::var("CARGO_CFG_TARGET_FEATURE")
                .unwrap_or_default()
                .split(',')
                .any(|v| v == "crt-static")
        {
            println!("cargo:rustc-link-arg-bin=kujo=-T{}", script.display());
        }
        // Only the standalone runner opts into packed relative relocations.
        // This needs a modern ELF loader. Leave general release targets alone.
        if env::var("KUJO_BYTECODE_LAYOUT").as_deref() == Ok("1")
            && env::var_os("CARGO_FEATURE_RUNTIME_NETWORK").is_some()
            && !env::var("CARGO_CFG_TARGET_FEATURE")
                .unwrap_or_default()
                .split(',')
                .any(|v| v == "crt-static")
        {
            println!("cargo:rustc-link-arg-bin=kujo-bytecode=-T{}", script.display());
            println!("cargo:rustc-link-arg-bin=kujo-bytecode=-Wl,-z,pack-relative-relocs");
        }
        if env::var_os("CARGO_FEATURE_DATA_RUNNER").is_some() {
            println!("cargo:rustc-link-arg-bin=kujo-data=-T{}", script.display());
        }
    }

    println!("cargo:rustc-check-cfg=cfg(kujo_deferred_cli)");
    println!("cargo:rustc-check-cfg=cfg(kujo_runtime_image)");
    println!("cargo:rerun-if-env-changed=KUJO_BUILDING_RUNTIME_IMAGE");

    println!("cargo:rustc-check-cfg=cfg(kujo_exec_launcher)");
    println!("cargo:rustc-check-cfg=cfg(kujo_embedded_bin)");
    println!("cargo:rerun-if-env-changed=KUJO_LINUX_PACKAGE");
    if env::var("KUJO_BUILDING_RUNTIME_IMAGE").as_deref() == Ok("binary") {
        println!("cargo:rustc-cfg=kujo_embedded_bin");
        return;
    }
    // The nested invocation builds only the runtime library. It must
    // neither rebuild itself nor generate a launcher.
    if env::var_os("KUJO_BUILDING_RUNTIME_IMAGE").is_some() {
        println!("cargo:rustc-cfg=kujo_runtime_image");
        return;
    }

    // Script-heavy builds can use the normal linked CLI instead of extracting
    // the embedded runtime before each launch. Native utility builds keep
    // their existing layout unless the builder explicitly opts in.
    println!("cargo:rerun-if-env-changed=KUJO_DIRECT_RUNTIME");
    if env::var("KUJO_DIRECT_RUNTIME").as_deref() == Ok("1") {
        return;
    }

    let static_crt = env::var("CARGO_CFG_TARGET_FEATURE")
        .is_ok_and(|features| features.split(',').any(|feature| feature == "crt-static"));
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu")
        || static_crt
        || env::var("PROFILE").as_deref() != Ok("release")
        || env::var_os("CARGO_FEATURE_RUNTIME_NETWORK").is_none()
    {
        return;
    }

    // Rerun the payload build when any of its source inputs change.
    for input in [
        "build.rs",
        "Cargo.toml",
        "Cargo.lock",
        "src",
        "vendor",
        "modules",
        "config",
        "schemas",
        "tools/kujo-doctor/kujo-pack.yaml",
        "docs/search/compatibility.json",
    ] {
        println!("cargo:rerun-if-changed={input}");
    }

    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let target = env::var("TARGET").expect("Cargo sets TARGET");
    let dir = out.join("runtime-target");
    // This matches the crate's feature names. Cargo's environment keys
    // replace hyphens with underscores and uppercase the enabled names.
    let mut features = env::vars_os()
        .filter_map(|(key, _)| {
            let key = key.to_str()?.strip_prefix("CARGO_FEATURE_")?;
            Some(key.to_ascii_lowercase().replace('_', "-"))
        })
        .collect::<Vec<_>>();
    features.sort_unstable();
    let features = features.join(",");
    // The child needs its own target lock. Share Cargo's jobserver rather
    // than starting a second unrestricted set of compiler processes.
    let mut cargo = Command::new(env::var_os("CARGO").expect("Cargo sets CARGO"));
    let package = env::var("KUJO_LINUX_PACKAGE").as_deref() == Ok("1")
        && target == "x86_64-unknown-linux-gnu";
    cargo.args(["rustc", "--locked", "--release"]);
    if package {
        cargo.args(["--bin", "kujo"]).env("KUJO_BUILDING_RUNTIME_IMAGE", "binary");
        println!("cargo:rustc-cfg=kujo_exec_launcher");
    } else {
        cargo.args(["--lib", "--crate-type", "cdylib"]).env("KUJO_BUILDING_RUNTIME_IMAGE", "1");
    }
    cargo
        .args(["--no-default-features", "--features", &features, "--target", &target])
        .arg("--target-dir")
        .arg(&dir);
    if let Some(jobserver) = env::var_os("CARGO_MAKEFLAGS") {
        cargo.env("MAKEFLAGS", jobserver);
    }
    let status = cargo.status().expect("start the Kujo runtime image build");
    assert!(status.success(), "Kujo runtime image build failed: {status}");
    let image = dir.join(target).join(if package { "release/kujo" } else { "release/libkujo.so" });
    assert!(image.is_file(), "Kujo runtime image is missing");
    // Place the startup, argument parsing, allocation and walk families
    // together. LTO otherwise scatters these paths among large parsers.
    // Keep startup constants and code beside loader data, ahead
    // of the deferred runtime. If mangling changes, unmatched input
    // sections retain their normal linker-defined positions.
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64") {
        let entry = out.join("native-entry.ld");
        std::fs::write(&entry, include_str!("src/native_entry.ld"))
            .expect("write native command layout");
        println!("cargo:rustc-link-arg-bin=kujo=-T{}", entry.display());
        if env::var_os("CARGO_FEATURE_FIND_FD").is_some() {
            println!("cargo:rustc-link-arg-bin=fd=-T{}", entry.display());
        }
    }
    let layout = out.join("runtime-image.ld");
    std::fs::write(
        &layout,
        "SECTIONS { .kujo.runtime : { KEEP(*(.kujo.runtime)) } } INSERT AFTER .rodata;\n",
    )
    .expect("write the Kujo runtime image section layout");
    println!("cargo:rustc-link-arg-bin=kujo=-T{}", layout.display());
    if env::var_os("CARGO_FEATURE_UTILITY_TOOLS").is_some() {
        for tool in ["du", "awk", "jq"] {
            println!("cargo:rustc-link-arg-bin={tool}=-T{}", layout.display());
        }
    }
    println!("cargo:rustc-env=KUJO_RUNTIME_IMAGE={}", image.display());
    println!("cargo:rustc-cfg=kujo_deferred_cli");
}
// Include every source affecting bytecode semantics. Build identity is independent
// of checkout location and Git availability (including packaged crates).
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
