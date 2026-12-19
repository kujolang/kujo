use std::env;

fn main() {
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
    if env::var("TARGET").as_deref() == Ok("x86_64-unknown-linux-gnu")
        && env::var("PROFILE").as_deref() == Ok("release")
    {
        // Pass the script as a separate linker argument so paths containing
        // spaces and commas do not get split by the compiler driver.
        let script = std::path::PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
            .join("src/cli_entry.ld");
        if env::var_os("CARGO_FEATURE_RUNTIME_NETWORK").is_some() {
            println!("cargo:rustc-link-arg-bin=kujo=-T{}", script.display());
        }
        if env::var_os("CARGO_FEATURE_DATA_RUNNER").is_some() {
            println!("cargo:rustc-link-arg-bin=kujo-data=-T{}", script.display());
        }
    }
}
