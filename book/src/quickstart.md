# 60-Second Quickstart

From a fresh clone of `almanac-ai`, run the built-in drift demo:

```sh
sh examples/drift-demo.sh
```

This builds `almanac` and two small stdio MCP fixture servers in a temporary directory:

1. `almanac generate` probes `fixture_server`, writes `.well-known/ard.json`, `.well-known/ai-catalog.json`, `.well-known/mcp/server-card.json`, and `baseline.json`.
2. `almanac check` runs against `fixture_server` and exits `0` with zero findings.
3. `almanac check` runs against `fixture_server_renamed` (where `render_scene` was renamed to `render_scenes` in source) and exits `1` with two `CRITICAL` findings: `announced-tool-missing` and `unannounced-tool-served`.

## Output formats

`check` and `validate` emit deterministic pretty JSON by default (`--format json`), or select:

```sh
almanac check --site site --format text --command ./my-server
almanac check --site site --format github
almanac validate --site site --format sarif > almanac.sarif
```

- `text`: compact human-readable pass/fail summary grouped with counts.
- `github`: emits `::error` / `::warning` workflow annotations and writes a Markdown summary table to `$GITHUB_STEP_SUMMARY`.
- `sarif`: valid SARIF 2.1.0 JSON for GitHub Code Scanning.
