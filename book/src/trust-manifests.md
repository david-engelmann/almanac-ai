# Trust Manifests, JCS, and Attestation Pinning

`almanac` validates trust manifests (`trustManifest` and plural `trustManifests`) in both `validate` and `check`, without implementing key management or JWS signing in version 1 (Amendment D).

## Verification layers

1. **RFC 8785 JCS canonicalization**: serializes the envelope (with `signature` stripped) using UTF-16 code unit key sorting, ECMAScript string escaping, and shortest-roundtrip `ryu` numbers.
2. **Detached ES256 (`P-256`) JWS verification**: supply local keys with `--trust-keys path/to/jwks.json` or resolve `did:web` documents over HTTPS with `--fetch-keys`.
3. **Subject and identity binding**: verifies that `subject.identifier`, `subject.type`, and `subject.digest` match the catalog entry, and binds singular publisher `did:web` identities to the publisher domain.
4. **Expiry and envelope removal**: warns on approaching expiry (`trust-manifest-expiring`), fails at `MAJOR` on expired envelopes (`trust-manifest-expired`), and fails `CRITICAL` (`trust-manifest-removed`) if a baselined envelope disappears.
5. **Attestation pinning and cross-origin binding**: in fetching runs (or `--fetch-attestations`), verifies each attestation's served SHA-256 digest, statement subject claim, and cross-origin descriptor declaration.

The exact same Rust verification code compiles to `wasm32-unknown-unknown` (via `p256`) inside the [Zero-Server WASM Drift Lab](./playground/).
