# MCP Server and AI Client Plugins

`almanac mcp` starts a zero-network, strictly read-only JSON-RPC 2.0 MCP server over stdio. Every exposed tool declares `readOnlyHint: true`, `destructiveHint: false`, `idempotentHint: true`, and `openWorldHint: false`.

## Exposed tools

1. `validate_catalog` -- validate URN anchoring, shape, query counts, SHA-256 digests, dual-path coherence, and ES256 trust manifests.
2. `check_drift` -- run an offline repo-mode three-way drift check against `baseline.json` and site artifacts.
3. `inspect_catalog` -- summarize publisher host, announced entries, digests, query counts, and trust manifests.
4. `explain_finding` -- explain severity, emitting module, root cause, and remediation for any finding kind.
5. `diff_paths` -- compare `/.well-known/ard.json` and `/.well-known/ai-catalog.json` entry by entry.

## Configure your AI client

Print copy-pasteable configuration for Claude Code, Codex, Cursor, or Gemini CLI:

```sh
almanac mcp-config claude-code
almanac mcp-config codex
almanac mcp-config cursor
almanac mcp-config gemini
```

Or install the multi-client plugin directly from this repository (`.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, `gemini-extension.json`, and `skills/almanac/SKILL.md`):

```text
/plugin install almanac --marketplace david-engelmann/almanac-ai
```
