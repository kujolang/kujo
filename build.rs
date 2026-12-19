use std::env;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(kujo_lazy_pdf)");
    println!("cargo:rustc-check-cfg=cfg(kujo_pdf_image)");
    println!("cargo:rerun-if-changed=src/cli_entry.ld");
    if env::var("TARGET").as_deref() == Ok("x86_64-unknown-linux-gnu")
        && env::var("PROFILE").as_deref() == Ok("release")
        && env::var_os("CARGO_FEATURE_RUNTIME_NETWORK").is_some()
    {
        // Pass the script as a separate linker argument so paths containing
        // spaces and commas do not get split by the compiler driver.
        let script = std::path::PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
            .join("src/cli_entry.ld");
        println!("cargo:rustc-link-arg-bin=kujo=-T{}", script.display());
    }
}
