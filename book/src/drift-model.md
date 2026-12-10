# The Three-Way Drift Model

`almanac check` compares three sides:

- **P (Published)**: `/.well-known/ard.json` and `/.well-known/ai-catalog.json` (plus deployed well-known paths in fetching runs).
- **B (Baseline)**: `baseline.json`, committed in the publisher repo like a lockfile.
- **L (Surface)**: the live MCP server, OpenAPI document, A2A agent card, `SKILL.md` files, and OAuth metadata.

## Severities and exit codes

| Severity | Meaning | Default CI behavior |
| --- | --- | --- |
| `CRITICAL` | Announced capability missing, unannounced capability served, dead/unreachable endpoint, digest mismatch, dual-path divergence, broken URN, or invalid trust signature/binding | Always exits `1` |
| `MAJOR` | Input/output schema change, skill edit, server version/capabilities change, auth change, OpenAPI breaking change, expired trust manifest, or legacy-only site | Exits `1` at default `--fail-at major` |
| `MINOR` | Description edits, `agents.json` mismatch, generic JSON media type, approaching trust expiry, or keyless signature silence | Exits `0` unless `--fail-at minor` |

An unparseable catalog or missing `baseline.json` exits `2` so a broken gate can never read as green.

## Expiring suppressions

Temporary suppressions live in `almanac.toml` with a mandatory `reason` and ISO `expires` date (`YYYY-MM-DD`). Once `today > expires`, the suppression stops holding and raises `suppression-expired` at `MAJOR`.
