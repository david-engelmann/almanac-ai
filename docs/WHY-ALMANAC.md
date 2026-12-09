# Why almanac

This page covers the problem almanac solves, why it matters now, how it works, and what it does on real runs. Every number below comes from a command shown on this page. The output each one quotes is committed in [examples/](../examples/).

## The problem

An agent finds a publisher's tools through a discovery catalog before it ever talks to the server. The catalog is a separate file, written once and published at a well known path, and nothing ties it to the code. A tool is renamed in source, a skill file is edited, an input schema changes, and the catalog keeps announcing the old surface. Agents get sent to tools that no longer exist and never learn about the ones that do. The failure is silent on both sides, because the server and the catalog are each valid on their own.

## Why it matters now

A publisher's catalog now lives at two paths, the Agentic Resource Discovery format at `/.well-known/ard.json` and the legacy `/.well-known/ai-catalog.json` for the readers still on it. That is two catalog files to keep in step with one live surface. Every hand edit is a chance for the three to disagree, and the place to catch that is CI, before the catalog ships.

## The mechanism

- **Generate from real artifacts.** `almanac generate` probes the live server surface, reads the skill files, OpenAPI documents and agent cards the site serves, and writes both catalog paths from one model so the pair cannot quietly split. The run also records a baseline of what the server served.
- **Check three things against each other.** `almanac check` compares the published catalog, the baseline and the live surface. Each divergence is a named finding with a severity, and the check exits 1 at or above the severity the publisher sets with `--fail-at`. A check that could not run exits 2, so a broken gate is never read as a pass.
- **Offline or live.** A check with only `--site` runs in repo mode and makes no network call. A check with a server command or URL probes the deployed surface.
- **Migrate without copying.** `almanac migrate` verifies a legacy `ai-catalog.json` against the live surface instead of trusting it, writes the dual path pair for the entries that verify, and reports the ones that fail.
- **Credentials stay in the environment.** A protected surface is probed with a token read from an environment variable, never from an argument or a file.

The full list of finding kinds, their severities and the exit codes is in [FINDINGS.md](FINDINGS.md).

## Measured results

All runs below were captured from this repository on the pinned toolchain in `rust-toolchain.toml`.

| What was measured | Result | Captured in |
| --- | --- | --- |
| Workspace test suite | 187 tests passed, 0 failed | `cargo test --workspace --locked` |
| A renamed tool | The clean check exits 0. Against the twin whose one tool was renamed in source, the live check reports 2 CRITICAL findings and exits 1 | [drift-demo.out](../examples/drift-demo.out) |
| A skill edited after generation | The offline check exits 0, then reports 2 CRITICAL digest mismatches and 1 MAJOR skill content change and exits 1. After regeneration it exits 0 again | [skill-edit-gate.out](../examples/skill-edit-gate.out) |
| A split catalog pair | Validate exits 0 on the generated pair. After one entry is pointed at another domain on the ARD path only, it reports 2 CRITICAL findings, a path divergence and an unanchored URN, and exits 1 | [validate-demo.out](../examples/validate-demo.out) |
| A stale legacy catalog | Migrate names the one tool the server no longer serves and exits 1. It writes the pair, the baseline and CI wiring, and the live check of the migrated site exits 0 | [migrate-demo.out](../examples/migrate-demo.out) |

## Reproduce

From a clone of this repository, run

```sh
cargo test --workspace --locked
sh examples/drift-demo.sh
sh examples/skill-edit-gate.sh
sh examples/validate-demo.sh
sh examples/migrate-demo.sh
```

Each script builds the CLI and the stdio fixture servers, writes only inside a temporary directory, and should print what the `.out` file beside it holds.

## Talking points

- Generation is the on ramp and the gate is the product. The catalog is checked against what the server actually serves, in CI, on every change.
- Both catalog paths come from one model, so the legacy path and the ARD path cannot drift apart by hand.
- Every finding is named, carries a severity, and maps to an exit code a CI system can act on.
- Migration verifies instead of copying, so a publisher on the legacy path does not carry dead entries into the new format.
