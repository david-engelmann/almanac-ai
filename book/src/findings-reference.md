# Complete Findings Reference

Every divergence `almanac` emits carries a `severity`, `kind`, optional `entry` URN, and `detail`. Findings are sorted deterministically by `(severity, kind, entry, detail)` with no wall-clock timestamps.

The canonical table of all 63 finding kinds and emitting modules lives in [docs/FINDINGS.md](https://github.com/david-engelmann/almanac-ai/blob/main/docs/FINDINGS.md).

## Most common CI findings and fixes

- **`announced-tool-missing` / `unannounced-tool-served` (`CRITICAL`)**: the MCP server added, removed, or renamed a tool without regenerating the catalog. Re-run `almanac generate` against the updated server and commit the new catalog pair + `baseline.json`.
- **`digest-mismatch` (`CRITICAL`)**: a `SKILL.md` file or `server-card.json` changed bytes after generation. Re-run `almanac generate` so the entry's `sha256:` digest and baseline match the published artifact.
- **`path-divergence` (`CRITICAL` / `MAJOR`)**: `/.well-known/ard.json` and `/.well-known/ai-catalog.json` were edited independently or one path is missing. Regenerate or run `almanac migrate`.
- **`tool-schema-changed` (`MAJOR`)**: an existing tool's `inputSchema` changed without updating `baseline.json`. Verify backwards compatibility and regenerate.
- **`authentication-changed` (`MAJOR`)**: an MCP server toggled open vs OAuth 401 or changed RFC 9728/8414 metadata (issuer, endpoints, or `scopes_supported`).
- **`trust-manifest-signature-invalid` / `trust-manifest-subject-mismatch` (`CRITICAL`)**: the detached ES256 JWS or subject digest does not match the envelope's RFC 8785 JCS bytes or entry digest.
