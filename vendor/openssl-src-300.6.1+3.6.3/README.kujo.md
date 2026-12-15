# OpenSSL source and object database

`upstream.crate` is the original openssl-src 300.6.1+3.6.3 registry package.
Its SHA-256 is `46eb8fb9fb3b61ce1c0f8a026c4c1a0714d3a9e138e7fbde78753ce2babc3846`.
The OpenSSL source and license are inside that archive. The Rust source
retains openssl-src's MIT and Apache-2.0 licenses; the patched OpenSSL files
retain their original Apache-2.0 notices.

The build verifies and unpacks the archive into Cargo's output directory.
It overlays the object database generator and its consumers. The generator
preserves NIDs, the name indices, and the serialized DER byte table. Each
builtin object refers to read-only names and DER by offset. Dynamically
registered objects still store pointers and use the existing ownership
flags. The addresses of builtin objects remain stable, with no table setup
or allocation when the object API first runs.

The qualification workflow links `tests/openssl_oid_compatibility.c`
against the candidate's own static library. The test compares every
builtin object with the original generated header in the same source
archive and exercises lookup, encoding, decoding, and registration.

On Linux, the build also packs the generated error reason strings into
read-only text and integer offsets. An OpenSSL once primitive populates
the public error records when OpenSSL first registers each table. Error
codes, messages, and subsequent dynamic registrations retain their
upstream behavior. The packed form avoids executable-relative relocations
for OpenSSL diagnostic strings before unrelated commands start.
