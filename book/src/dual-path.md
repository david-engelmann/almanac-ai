# The Dual-Path Contract

Two live discovery populations currently read different paths:

- Conformant ARD registries and Lighthouse `13.6.0+` read `/.well-known/ard.json`.
- MCP server-card clients and pre-migration crawlers still read `/.well-known/ai-catalog.json`.

![Dual-path contract](media/dual-path-contract-dark.svg)

## One internal model, two files

Every `almanac generate` and `almanac migrate` run constructs one canonical internal catalog and writes both `/.well-known/ard.json` and `/.well-known/ai-catalog.json` with identical host metadata and entries arrays.

- **Key ordering**: object keys are sorted, formatted with 2-space indent, LF endings, and one trailing newline so git diffs stay clean.
- **Drift backstop**: `almanac check` and `almanac validate` fail at `CRITICAL` (`path-divergence`) if the two entries arrays ever differ, and at `MAJOR` if `ai-catalog.json` is deleted while `ard.json` exists.
- **Sunset discipline**: `almanac` notes the dual-path status in every generation report and never silently deletes `ai-catalog.json`.

## SEP-2127 server cards

When an MCP surface is present, `almanac` writes the server card in the SEP-2127 Final shape (`$schema`, reverse-DNS `name`, `version`, 100-char `description`, `remotes`) at:

1. `/.well-known/mcp/server-card.json` (always written and referenced by catalog `url` + `sha256:` digest).
2. `<endpoint>/server-card` (written into the site whenever the endpoint lives on the publisher's own origin).
