# Streamable HTTP and Protected OAuth Surfaces

`almanac` speaks both the current stateless MCP `2026-07-28` revision (`server/discover` + `_meta` + `MCP-Protocol-Version`, `Mcp-Method`, and `Mcp-Name` headers) and the stateful `2025-06-18` / `2025-11-25` `initialize` ladder as a fallback.

![Protected OAuth and trust verification](media/auth-and-trust-dark.svg)

## The authenticated ladder

1. **Open**: `server/discover` or `initialize` succeeds and `almanac` walks `tools/list`, `resources/list`, `prompts/list`, `resources/templates/list`, and `resources/read`.
2. **Protected with OAuth metadata (HTTP 401)**: inspects `WWW-Authenticate` `resource_metadata` or `/.well-known/oauth-protected-resource` (RFC 9728), resolves each authorization server's metadata (RFC 8414 / OIDC discovery), and hashes every field (`issuer`, `authorization_endpoint`, `token_endpoint`, `jwks_uri`, `scopes_supported`, `resource`).
3. **Credential-aware live walk**: when `ALMANAC_TOKEN` (or `--token-env NAME`) is set in the environment, `almanac` retries the MCP endpoint with `Authorization: Bearer <token>`. The token is never read from flags or files and never sent to third-party metadata hosts.
4. **Honest degradation**: without a credential (or when the server refuses it), `check` compares the SEP-2127 server card, catalog, baseline, and OAuth metadata, labels the report `declared-evidence-only`, and never prints a fake live pass.
