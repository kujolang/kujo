#![forbid(unsafe_code)]

use std::{env, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=scripts/cli_entry.ld");
    if env::var("TARGET").as_deref() == Ok("x86_64-unknown-linux-gnu")
        && env::var("PROFILE").as_deref() == Ok("release")
    {
        // Keep startup code on fewer pages, including on dynamic PIE builds.
        // Pass the path as one argument so commas and spaces survive.
        let script =
            PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("scripts/cli_entry.ld");
        for bin in ["kujo", "kujo-run"] {
            println!("cargo:rustc-link-arg-bin={bin}=-T{}", script.display());
        }
    }
}
