# Overview and Why Almanac

**almanac** is a deterministic drift gate for agent discovery catalogs.

A publisher's catalog is the listing AI agents and registries read before they ever reach a server, published in the Agentic Resource Discovery (ARD) format at `/.well-known/ard.json` and on the legacy path at `/.well-known/ai-catalog.json`. When a tool is renamed in source, a `SKILL.md` file is edited on disk, an OpenAPI document gains a required parameter, or an OAuth scope disappears, the catalog keeps announcing the old surface unless CI gates it.

**Generation is the on-ramp. The gate is the product.**

![How Almanac gates drift](media/how-it-works-dark.svg)

## What almanac guarantees

- **Three-way comparison (`P x B x L`)**: compares the published catalog (`P`), the repo lockfile `baseline.json` (`B`), and the live or declared surface (`L`).
- **Dual-path lockstep**: emits `/.well-known/ard.json` and `/.well-known/ai-catalog.json` from one internal model and fails `CRITICAL` if the pair diverges.
- **SEP-2127 server cards**: writes `<endpoint>/server-card` and `/.well-known/mcp/server-card.json` with `sha256:` digest binding.
- **Honest protected-surface handling**: never prints a live pass on an OAuth 401 surface unless a publisher credential from the environment (`ALMANAC_TOKEN`) unlocks the live walk; otherwise verifies declared server card and RFC 9728/8414 OAuth metadata as `declared-evidence-only`.
- **Cryptographic trust verification**: validates RFC 8785 JCS canonical bytes, detached ES256 (`P-256`) JWS signatures, `did:web` keys, attestation SHA-256 pins, statement subjects, and cross-origin descriptors.
- **Deterministic CI exit semantics**: `0` = no drift at or above `--fail-at`, `1` = drift detected, `2` = check could not run.

Try the engine directly in browser memory with zero network calls on the [Zero-Server WASM Drift Lab](./playground/).
