#![forbid(unsafe_code)]

use std::{env, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // RELR reduces the loader's relocation table without disabling PIE.
    // Only use the native glibc loader. Cross builds and the Ubuntu 22.04
    // release builder must keep the older relocation format.
    if env::var("PROFILE").as_deref() != Ok("release")
        || env::var("HOST") != env::var("TARGET")
        || env::var("TARGET").as_deref() != Ok("x86_64-unknown-linux-gnu")
        || env::var("CARGO_CFG_TARGET_FEATURE")
            .is_ok_and(|s| s.split(',').any(|f| f == "crt-static"))
    {
        return;
    }
    let Ok(output) = Command::new("getconf").arg("GNU_LIBC_VERSION").output() else { return };
    let version = String::from_utf8_lossy(&output.stdout);
    let minor = version.trim().strip_prefix("glibc 2.").and_then(|s| s.parse::<u32>().ok());
    if output.status.success() && minor.is_some_and(|v| v >= 36) {
        for bin in ["kujo", "kujo-run"] {
            println!("cargo:rustc-link-arg-bin={bin}=-Wl,-z,pack-relative-relocs");
        }
    }
}
