# Generating Catalogs and Precedence Rules

`almanac generate` builds a publisher catalog from live surfaces and repo artifacts according to strict deterministic precedence rules.

## Command inputs

```sh
almanac generate \
  --site ./site \
  --domain example.com \
  --name "Example Host" \
  --url https://example.com/mcp \
  --openapi ./openapi.yaml \
  --agent-card ./agent.json \
  --skill ./skills/audit/SKILL.md
```

A REST-only site requires no MCP `--url` or `--command`; pass `--openapi`, `--agent-card`, or `--skill` and `almanac` generates the dual-path catalog with no MCP entry or server card.

## Precedence rules

1. **Existence is never editorial**: `almanac.toml` may suppress an entry with an explicit reason and expiry date, but never invent a tool or endpoint that live or declared evidence does not show.
2. **Live beats declared, declared beats inferred**: an open (or credentialed) MCP probe wins tool names, schemas, prompts, resources, and protocol version. Unreachable or unauthenticated surfaces fall back to the SEP-2127 server card.
3. **Skills are file truth**: `SKILL.md` YAML frontmatter supplies `name` and `description`, and the file's SHA-256 bytes enter `baseline.json`.
4. **Host name order**: `--name` flag > `almanac.toml` `[host]` > repo manifests (`package.json`, `Cargo.toml`, `pyproject.toml`) > `--domain`.
5. **Deterministic queries**: `representativeQueries` come from `almanac.toml` or fixed templates over entry descriptions and capability names, never from an LLM call.
6. **Corroboration only**: `agents.json` never creates entries during generation; `check` cross-checks it at `MINOR`.
