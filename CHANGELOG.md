# Changelog

All notable changes to `almanac-ai` (`almanac-core` and `almanac-cli`) are documented in this file.

## [0.1.0] - 2026-12-09

### Added
- **Three-way drift gate (`almanac check`)**: compares published dual-path catalogs (`/.well-known/ard.json` and `/.well-known/ai-catalog.json`), repo `baseline.json`, and live or declared surfaces across 60+ deterministic finding kinds with `CRITICAL`, `MAJOR`, and `MINOR` severities and `0`/`1`/`2` CI exit codes.
- **Catalog generator (`almanac generate`)**: generates dual-path ARD v0.91 catalogs, SEP-2127 Final MCP server cards (`<endpoint>/server-card` and `/.well-known/mcp/server-card.json`), OpenAPI (JSON/YAML with local `$ref` expansion), A2A 1.0.1 agent cards, `SKILL.md` hashes, repo metadata fallbacks, `almanac.toml` editorial overrides and expiring suppressions, and REST-only catalogs.
- **Catalog validator (`almanac validate`)**: verifies URN anchoring, `url`/`data` exclusivity, entry completeness, representative query counts, SHA-256 digests, dual-path coherence, RFC 8785 JCS canonicalization, ES256 detached JWS trust manifest signatures, `did:web` resolution, attestation pinning, and cross-origin descriptor binding.
- **Legacy migration (`almanac migrate`)**: verifies stranded `/.well-known/ai-catalog.json` entries against live surfaces and repo artifacts before emitting the dual-path pair, baseline, and CI gate workflow.
- **Streamable HTTP & OAuth ladder**: stateless MCP `2026-07-28` (`server/discover` + `_meta` + `MCP-Protocol-Version`/`Mcp-Method`/`Mcp-Name` headers), stateful `2025-06-18`/`2025-11-25` fallback ladder, SSE response parsing, RFC 9728/8414 OAuth metadata discovery, and `ALMANAC_TOKEN` credential-aware live walks.
- **CLI ergonomics & CI outputs**: `--version`/`-V`, `completions` (`bash`, `zsh`, `fish`, `powershell`), and `--format json|text|sarif|github` with `$GITHUB_STEP_SUMMARY` Markdown tables and SARIF 2.1.0 output.
- **Read-only local MCP server & multi-client plugins**: `almanac mcp` (5 read-only annotated tools), `almanac mcp-config`, `.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, `gemini-extension.json`, and `skills/almanac/SKILL.md`.
- **Zero-server browser WASM Drift Lab (`playground/`)**: interactive in-browser validator, 3-way drift comparison lab, and RFC 8785 JCS/SHA-256 inspector compiled from `almanac-core` for `wasm32-unknown-unknown`.
- **Composite GitHub Action, installers & operator handbook**: prebuilt SHA-256-verified binary download in `action.yml`, `install.sh`, `install.ps1`, Homebrew formula, SLSA provenance release workflow, and 12-chapter `mdBook` handbook.
