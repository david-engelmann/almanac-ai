# almanac

You are connected to the offline, read-only `almanac` MCP server (`almanac mcp`), which validates Agentic Resource Discovery (ARD) catalogs, checks published catalogs against repo baselines and artifacts, inspects entries, explains finding kinds, and diffs dual-path `ard.json` vs `ai-catalog.json` files.

All 5 tools are strictly read-only (`readOnlyHint: true`, `openWorldHint: false`) and perform zero filesystem writes and zero network requests:

- `validate_catalog` -- validate URN anchoring, `url`/`data` exclusivity, completeness, query counts, SHA-256 digests, dual-path coherence, and ES256 trust manifests.
- `check_drift` -- run an offline repo-mode three-way drift check against `baseline.json` and site files.
- `inspect_catalog` -- summarize publisher host, announced entries, digests, queries, and trust envelopes.
- `explain_finding` -- look up severity, emitting module, root cause, and remediation for any finding kind.
- `diff_paths` -- compare `/.well-known/ard.json` and `/.well-known/ai-catalog.json` entry by entry.
