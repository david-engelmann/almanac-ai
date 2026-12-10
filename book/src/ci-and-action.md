# CI Integration, GitHub Action, and SARIF

Add `almanac` to any repository in two steps: commit `baseline.json` beside `.well-known/` and wire the pinned composite Action.

```yaml
name: Discovery gate
on:
  pull_request:
  schedule:
    - cron: "0 6 * * *"

jobs:
  almanac:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: david-engelmann/almanac-ai@v0.1.0
        with:
          site: .
          fail-at: major
```

## Action inputs

| Input | Default | Description |
| --- | --- | --- |
| `site` | `.` | Directory holding `.well-known/` and `baseline.json` |
| `fail-at` | `major` | Lowest severity that exits `1` (`critical`, `major`, `minor`) |
| `target` | `""` | Live MCP endpoint URL; omitted resolves from server card or falls back to repo mode |
| `version` | `0.1.0` | Pinned `almanac-cli` version (downloads SHA-256-verified release binary, falls back to `cargo install`) |
| `format` | `github` | Output format (`json`, `text`, `sarif`, or `github`) |
| `fetch-remote` | `false` | Fetch remote artifacts, OpenAPI specs, agent cards, and served catalogs |
| `token-env` | `ALMANAC_TOKEN` | Environment variable holding a bearer token for protected MCP endpoints |
| `sarif-file` | `""` | Optional file path to write SARIF 2.1.0 output |

## GitHub Code Scanning (SARIF)

Set `format: sarif` and `sarif-file: almanac.sarif`, then upload with `github/codeql-action/upload-sarif@v3`.
