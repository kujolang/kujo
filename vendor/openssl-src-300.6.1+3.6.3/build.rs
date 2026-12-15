use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const UPSTREAM_SHA: &str = "46eb8fb9fb3b61ce1c0f8a026c4c1a0714d3a9e138e7fbde78753ce2babc3846";
    const PATCHED_FILES: &[&str] = &[
        "crypto/asn1/a_object.c",
        "crypto/asn1/tasn_enc.c",
        "crypto/objects/obj_dat.c",
        "crypto/objects/obj_dat.pl",
        "crypto/objects/obj_lib.c",
        "include/crypto/asn1.h",
    ];

    println!("cargo:rerun-if-changed=upstream.crate");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=OPENSSL_SRC_PERL");
    println!("cargo:rerun-if-env-changed=PERL");

    let archive = fs::read("upstream.crate")?;
    assert_eq!(format!("{:x}", Sha256::digest(&archive)), UPSTREAM_SHA);
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let extracted = output.join("openssl-src-300.6.1+3.6.3");
    if extracted.exists() {
        fs::remove_dir_all(&extracted)?;
    }
    tar::Archive::new(GzDecoder::new(archive.as_slice())).unpack(&output)?;

    let source = extracted.join("openssl");
    for file in PATCHED_FILES {
        let patch = PathBuf::from("patches").join(file);
        println!("cargo:rerun-if-changed={}", patch.display());
        fs::copy(patch, source.join(file))?;
    }

    let perl = env::var_os("OPENSSL_SRC_PERL").or_else(|| env::var_os("PERL"));
    let header = Command::new(perl.unwrap_or_else(|| "perl".into()))
        .args(["crypto/objects/obj_dat.pl", "include/openssl/obj_mac.h"])
        .current_dir(&source)
        .output()?;
    if !header.status.success() {
        return Err(format!(
            "generating packed OpenSSL object data failed: {}",
            String::from_utf8_lossy(&header.stderr)
        )
        .into());
    }
    fs::rename(
        source.join("crypto/objects/obj_dat.h"),
        source.join("crypto/objects/obj_dat.reference.h"),
    )?;
    fs::write(source.join("crypto/objects/obj_dat.h"), header.stdout)?;
    Ok(())
}
