use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rustc-check-cfg=cfg(kujo_deferred_cli)");
    println!("cargo:rustc-check-cfg=cfg(kujo_runtime_image)");
    println!("cargo:rerun-if-env-changed=KUJO_BUILDING_RUNTIME_IMAGE");

    // The nested invocation builds only the runtime library. It must
    // neither rebuild itself nor generate a launcher.
    if env::var_os("KUJO_BUILDING_RUNTIME_IMAGE").is_some() {
        println!("cargo:rustc-cfg=kujo_runtime_image");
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
    cargo
        .args(["rustc", "--locked", "--release", "--lib", "--crate-type", "cdylib"])
        .args(["--no-default-features", "--features", &features, "--target", &target])
        .arg("--target-dir")
        .arg(&dir)
        .env("KUJO_BUILDING_RUNTIME_IMAGE", "1");
    if let Some(jobserver) = env::var_os("CARGO_MAKEFLAGS") {
        cargo.env("MAKEFLAGS", jobserver);
    }
    let status = cargo.status().expect("start the Kujo runtime image build");
    assert!(status.success(), "Kujo runtime image build failed: {status}");
    let image = dir.join(target).join("release/libkujo.so");
    assert!(image.is_file(), "Kujo runtime image is missing");
    // Keep optional engines out of the run of pages containing startup,
    // directory traversal and the standard library. Fat LTO otherwise
    // interleaves these with regex compilation, grep and decompression.
    // Unmatched sections retain the linker's normal layout.
    let optional = out.join("optional-code.ld");
    std::fs::write(
        &optional,
        r#"SECTIONS {
  .kujo.optional : {
    *(.text.*regex_* .text.*aho_corasick* .text.*clap_builder* .text.*4kujo6search*)
    *(.text.*jiff* .text.*serde* .text.*rayon* .text.*crossbeam* .text.*backtrace*)
    *(.text.*rustc_demangle* .text.*addr2line* .text.*gimli* .text.*miniz_oxide*)
    *(.text.*ZSTD* .text.*HUF_* .text.*FSE_* .text.unlikely.*)
  }
} INSERT BEFORE .text;
"#,
    )
    .expect("write optional engine layout");
    println!("cargo:rustc-link-arg-bin=kujo=-Wl,-T,{}", optional.display());
    if env::var_os("CARGO_FEATURE_FIND_FD").is_some() {
        println!("cargo:rustc-link-arg-bin=fd=-Wl,-T,{}", optional.display());
    }
    let layout = out.join("runtime-image.ld");
    std::fs::write(
        &layout,
        "SECTIONS { .kujo.runtime : { KEEP(*(.kujo.runtime)) } } INSERT AFTER .rodata;\n",
    )
    .expect("write the Kujo runtime image section layout");
    println!("cargo:rustc-link-arg-bin=kujo=-Wl,-T,{}", layout.display());
    println!("cargo:rustc-env=KUJO_RUNTIME_IMAGE={}", image.display());
    println!("cargo:rustc-cfg=kujo_deferred_cli");
}
