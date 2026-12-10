<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/almanac-lockup-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/almanac-lockup-light.svg">
  <img alt="almanac v0.1.0 lockup" src="docs/media/almanac-lockup-dark.svg" width="100%">
</picture>

# almanac

![almanac overview](docs/assets/hero.svg)

almanac is a drift gate for agent discovery catalogs. A publisher's catalog is the listing agents read before they ever reach the server, published in the Agentic Resource Discovery (ARD) format at `/.well-known/ard.json` and on the legacy path at `/.well-known/ai-catalog.json`. When the catalog and the server disagree, agents get sent to tools that no longer exist and never learn about the ones that do. almanac catches that the moment it happens.

[![CI](https://github.com/david-engelmann/almanac-ai/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/almanac-ai/actions/workflows/ci.yml) [![Crates.io](https://img.shields.io/crates/v/almanac-cli.svg)](https://crates.io/crates/almanac-cli) [![Docs.rs](https://docs.rs/almanac-core/badge.svg)](https://docs.rs/almanac-core) [![Handbook](https://img.shields.io/badge/handbook-mdBook-38bdf8.svg)](https://david-engelmann.github.io/almanac-ai/) [![WASM Drift Lab](https://img.shields.io/badge/playground-WASM-2dd4bf.svg)](https://david-engelmann.github.io/almanac-ai/playground/) [![Release v0.1.0](https://img.shields.io/github/v/release/david-engelmann/almanac-ai)](https://github.com/david-engelmann/almanac-ai/releases/tag/v0.1.0) [![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange.svg)](Cargo.toml) [![License MIT/Apache-2.0](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE-MIT)

[Run it](#run-it-from-a-clone) | [Install](#install) | [Drift Lab (WASM)](https://david-engelmann.github.io/almanac-ai/playground/) | [Architecture](#architecture) | [Use in CI](#use-in-ci) | [MCP & Plugins](#mcp-server-and-ai-client-plugins) | [Docs](#docs)

## Live terminal walkthrough and browser Drift Lab

![almanac CLI walkthrough recording](docs/media/demo.gif)

Try the production Rust validation, 3-way drift engine, and RFC 8785 JCS / ES256 verifier directly in your browser with zero server calls or API keys on the [Zero-Server WASM Drift Lab](https://david-engelmann.github.io/almanac-ai/playground/), featuring six interactive scenarios (`Clean Dual-Path`, `Renamed Tool`, `Dual-Path Split + URN`, `Skill + Schema Drift`, `OAuth 401 Metadata`, and `ES256 Trust Manifest`).

## Run it from a clone

The script below builds the CLI and two small stdio fixture servers, generates a catalog from the first, checks it clean, then checks it against a twin whose one tool was renamed in source. It writes only inside a temporary directory.

```sh
git clone https://github.com/david-engelmann/almanac-ai
cd almanac-ai
sh examples/drift-demo.sh
```

The clean check exits `0` with no findings. The renamed twin fails the gate. This is the last step of the real output; the whole run is in [examples/drift-demo.out](examples/drift-demo.out).

```text
$ almanac check --site site --command fixture_server_renamed
{
  "mode": "live",
  "counts": {
    "CRITICAL": 2,
    "INFO": 0,
    "MAJOR": 0,
    "MINOR": 0
  },
  "fail_at": "MAJOR",
  "findings": [
    {
      "severity": "CRITICAL",
      "kind": "announced-tool-missing",
      "entry": "urn:air:example.com:mcp:telorama",
      "detail": "catalog announces tool render_scene, live server does not serve it"
    },
    {
      "severity": "CRITICAL",
      "kind": "unannounced-tool-served",
      "entry": "urn:air:example.com:mcp:telorama",
      "detail": "live server serves tool render_scenes, catalog never announced it"
    }
  ]
}
exit 1
```

## Install

Install prebuilt binaries (`Linux x86_64/aarch64`, `macOS aarch64/x86_64`, `Windows x86_64`) verified against `SHA256SUMS.txt`, install via Cargo / `cargo-binstall` / Homebrew, or embed the GitHub Action directly.

```sh
# Prebuilt binary (POSIX, SHA256SUMS-verified)
curl -fsSL https://raw.githubusercontent.com/david-engelmann/almanac-ai/v0.1.0/install.sh | sh

# Cargo / cargo-binstall / Homebrew
cargo install almanac-cli --locked
cargo binstall almanac-cli
brew install --formula packaging/homebrew/almanac.rb
```

Windows PowerShell (`x86_64-pc-windows-msvc`):

```powershell
irm https://raw.githubusercontent.com/david-engelmann/almanac-ai/v0.1.0/install.ps1 | iex
```

Generate shell completions (`bash`, `zsh`, `fish`, or `powershell`):

```sh
almanac completions zsh > ~/.zfunc/_almanac
```

## Scope and boundaries

| almanac does | almanac does not |
| --- | --- |
| Generate the ARD catalog at `/.well-known/ard.json` and legacy `/.well-known/ai-catalog.json` from one model | Remove the legacy path on its own |
| Record a `baseline.json` lockfile of what the server served at generation | Treat a broken gate as a pass (`exit 2` when a check cannot run) |
| Compare catalog, baseline, and live or declared surface (`json`, `text`, `sarif`, `github`) | Fetch remote documents on an offline check without an HTTP target or `--fetch-remote` |
| Probe an OAuth-protected surface live with a bearer credential from `ALMANAC_TOKEN` | Take a credential from an argument or a file |
| Verify RFC 8785 JCS + ES256 trust manifests, `did:web`, and attestation pins | Author JWS signatures or manage publisher keys (Amendment D) |
| Verify a legacy `ai-catalog.json` before migrating it to dual-path | Silently carry or drop an entry that fails verification |

## Architecture

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/how-it-works-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/how-it-works-light.svg">
  <img alt="almanac three-way drift gate pipeline" src="docs/media/how-it-works-dark.svg" width="100%">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/dual-path-contract-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/dual-path-contract-light.svg">
  <img alt="almanac dual-path and SEP-2127 contract" src="docs/media/dual-path-contract-dark.svg" width="100%">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/auth-and-trust-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/auth-and-trust-light.svg">
  <img alt="almanac OAuth ladder and trust manifest verification" src="docs/media/auth-and-trust-dark.svg" width="100%">
</picture>

## Measured throughput

Measured locally with `cargo run --release --locked -p almanac-core --example bench` on Apple Silicon (`v0.1.0`).

| Operation | Latency per op | Throughput |
| --- | --- | --- |
| `jcs::canonicalize` (trust envelope) | `1,282 ns/op` | `779,850 ops/s` |
| `hash::sha256_hex` (canonical manifest) | `1,605 ns/op` | `622,916 ops/s` |
| `trust::verify_detached_jws` (ES256 P-256) | `35,893 ns/op` | `27,860 ops/s` |
| `drift::check` (3-way live tool rename) | `42,064 ns/op` | `23,774 ops/s` |
| `drift::check` (3-way live clean) | `43,511 ns/op` | `22,983 ops/s` |
| `validate::validate_catalog_with_keys` (dual-path + ES256) | `46,984 ns/op` | `21,284 ops/s` |

## What it does

almanac generates a publisher catalog from a project's live server surface and its skill files, writing the SEP-2127 MCP server card as it goes, and writes both paths from one model so the pair can never quietly split. That generation run also records a baseline of what the server served. Every later check compares the published catalog, the baseline, and the live surface, and fails in CI when they diverge. A renamed tool, a tool the catalog never announced, a changed input or output schema, a skill file edited after generation, or a catalog entry whose referenced artifact no longer matches its recorded digest is a named finding with a severity, and the check exits nonzero at or above the severity the publisher sets.

Generation is the on-ramp. The gate is the product.

## Commands

- `generate` writes the dual-path catalog (`/.well-known/ard.json` and `/.well-known/ai-catalog.json`) and `baseline.json` from repo artifacts and the live surface. Protected surfaces are generated from their server card unless `ALMANAC_TOKEN` (or `--token-env`) enables a live walk. OpenAPI documents (JSON/YAML with `$ref`), A2A 1.0.1 agent cards, `SKILL.md` files, `almanac.toml`, and `--name` / repo metadata overrides follow deterministic precedence.
- `validate` checks a catalog beyond schema (`--format json|text|sarif|github`), covering URN anchoring, `url`/`data` exclusivity, entry completeness, query counts, dual-path coherence, RFC 8785 JCS, ES256 signatures (`--trust-keys`, `--fetch-keys`), and attestation pins (`--fetch-attestations`).
- `check` is the drift gate for CI (`--format json|text|sarif|github`), running offline in repo mode or live against stdio / Streamable HTTP (MCP `2026-07-28` `server/discover` + `2025` fallback), verifying OAuth 401 RFC 9728/8414 metadata, remote artifacts (`--fetch-remote`), `application/ard+json` media type, and `/agents.json` endpoints.
- `migrate` verifies a stranded legacy `ai-catalog.json` against the live surface and repo files instead of blindly copying it, emitting the dual-path pair, baseline, and CI wiring while reporting any entries that fail verification.
- `mcp` & `mcp-config` start the read-only local stdio MCP server or print setup snippets for Claude Code, Codex, Cursor, and Gemini CLI.
- `completions` emits shell completion scripts for `bash`, `zsh`, `fish`, and `powershell`.

## Use in CI

The gate ships as a composite GitHub Action in this repository. A workflow step adopts it in its pinned form.

```yaml
- uses: david-engelmann/almanac-ai@v0.1.0
  with:
    site: .
    fail-at: major
```

The Action installs the pinned CLI (downloading the SHA-256-verified prebuilt binary with `cargo install` fallback) and runs check against the repository it stands in. The site input names the directory holding the catalog and the baseline and defaults to the repository root. The fail-at input sets the lowest severity that fails the job and defaults to major. The target input names a live surface to probe, and when it stays unset the check resolves its endpoint from the catalog itself, probing the endpoint it finds and falling back to the offline repo mode only when the catalog names none. The version input pins the CLI the Action installs and defaults to 0.1.0, and moving it is a deliberate edit rather than a change the gate absorbs silently. Check exits 0 when the surface matches the baseline, 1 on drift at or above the chosen severity, and 2 when the check itself could not run, so a broken gate never reads as a passing one.

Set `format: sarif` and `sarif-file: almanac.sarif` to upload findings directly to GitHub Code Scanning, or keep the default `format: github` for inline annotations and `$GITHUB_STEP_SUMMARY` tables.

A repository that does not use the Action can build the CLI from this source and run the same command as a step.

```sh
cargo install --path crates/almanac-cli --locked
almanac check --site . --fail-at major
```

## MCP server and AI client plugins

`almanac mcp` exposes 5 strictly read-only tools (`readOnlyHint: true`, `openWorldHint: false`): `validate_catalog`, `check_drift`, `inspect_catalog`, `explain_finding`, and `diff_paths`.

```sh
almanac mcp-config claude-code
almanac mcp-config codex
almanac mcp-config cursor
almanac mcp-config gemini
```

Install the plugin bundle directly in Claude Code (with bundled `.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, `gemini-extension.json`, and `skills/almanac/SKILL.md`):

```text
/plugin install almanac --marketplace david-engelmann/almanac-ai
```

## Related repos

- [telorama](https://github.com/david-engelmann/telorama), the OpenTelemetry & AI-agent session visualization engine whose stdio MCP surface the design gate's cheapest failure test ran against (`docs/DESIGN.md`, section 9).

## Docs

- [Operator Handbook (12 Chapters)](https://david-engelmann.github.io/almanac-ai/) & [Zero-Server WASM Drift Lab](https://david-engelmann.github.io/almanac-ai/playground/)
- [docs/WHY-ALMANAC.md](docs/WHY-ALMANAC.md), problem framing, measured demo runs, and talking points.
- [docs/FINDINGS.md](docs/FINDINGS.md), every finding kind, its severity, and exit codes.
- [docs/DESIGN.md](docs/DESIGN.md), the design record.
- [docs/HTTP-TRANSPORT.md](docs/HTTP-TRANSPORT.md), the Streamable HTTP probe and the authenticated path.
- [DECISIONS.md](DECISIONS.md), decisions and named work across 63 slices.
- [examples/](examples/), runnable drift, validate, migrate, and skill-edit demos and captured outputs ([docs/README.md](docs/README.md)).
- [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), [SECURITY.md](SECURITY.md).

## License

Dual licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
