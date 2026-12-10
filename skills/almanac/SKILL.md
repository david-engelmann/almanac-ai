---
name: almanac
description: Audit, validate, generate, migrate, and drift-gate Agentic Resource Discovery (ARD) catalogs (/.well-known/ard.json and /.well-known/ai-catalog.json), SEP-2127 MCP server cards, OpenAPI specs, A2A agent cards, and SKILL.md manifests. Use when checking discovery metadata drift, validating dual-path coherence or ES256 trust manifests, or migrating legacy catalogs.
---

# almanac

`almanac` is a deterministic drift gate for agent discovery catalogs. It generates dual-path ARD catalogs (`/.well-known/ard.json` and `/.well-known/ai-catalog.json`), records a repo-side `baseline.json` lockfile of what the server actually served, and compares published catalog, baseline, and live or declared surfaces so agents never get sent to tools that moved or vanished.

## Requirements

Check that `almanac` is installed on `PATH`:

```sh
almanac --version
```

If missing, install from Crates.io (`cargo install almanac-cli --locked`) or via `install.sh`.

## Validate and inspect a catalog

Run `validate` to check URN anchoring, `url`/`data` exclusivity, entry completeness, representative query counts, SHA-256 digests, dual-path coherence, and ES256 trust manifests:

```sh
almanac validate --site . --format text
```

Exit `0` means sound (or warnings only), `1` means `MAJOR` or `CRITICAL` validation errors, and `2` means unreadable or malformed input.

## Run the drift gate

Run `check` offline in repo mode or live against a deployed MCP surface:

```sh
almanac check --site . --fail-at major --format text
almanac check --site . --url https://example.com/mcp --fail-at major
```

For OAuth-protected MCP endpoints, pass a bearer token via `ALMANAC_TOKEN` (never via command-line flags or files) or let `check` evaluate declared server-card and RFC 9728/8414 auth metadata evidence.

## Migrate a legacy ai-catalog.json

Verify a stranded legacy catalog against the live surface before emitting the dual-path pair, `baseline.json`, and CI workflow:

```sh
almanac migrate --site . --url https://example.com/mcp --ci .github/workflows/almanac.yml
```

## MCP tools

When running through `almanac mcp`, five strictly read-only tools (`readOnlyHint: true`, `openWorldHint: false`) are exposed over JSON-RPC 2.0 stdio:

- `validate_catalog` checks a catalog file, site directory, or raw JSON string beyond schema.
- `check_drift` runs an offline repo-mode three-way drift check against `baseline.json` and site artifacts.
- `inspect_catalog` summarizes host metadata, announced entries, digests, query counts, and trust envelopes.
- `explain_finding` explains any finding kind, its severity, root cause, and remediation.
- `diff_paths` compares `/.well-known/ard.json` and `/.well-known/ai-catalog.json` entry by entry.
