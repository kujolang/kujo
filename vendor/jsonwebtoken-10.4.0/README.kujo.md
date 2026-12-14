# Kujo vendor changes

The source is jsonwebtoken 10.4.0 from crates.io, licensed under MIT.
Kujo adds operation-scoped provider entry points that share the upstream
encoder, decoder, and claim validation. The existing process-default
entry points share the same implementation. Kujo compiles its HS256
provider from the HMAC and SHA-256 implementations already used by the
runtime. The upstream tests, documentation, and license are included.
