# Migrating Legacy Catalogs

More than half of measured ARD publishers still serve only `/.well-known/ai-catalog.json`, leaving them invisible to conformant ARD registries.

`almanac migrate` treats an existing `ai-catalog.json` as an unverified claim rather than blind truth:

```sh
almanac migrate --site . --url https://example.com/mcp --ci .github/workflows/almanac.yml
```

## What migrate does

1. **Verifies every entry**: probes the live MCP surface (or declared card for protected endpoints), validates `SKILL.md` frontmatter and hashes, and checks OpenAPI/A2A documents.
2. **Reports false claims**: any tool or skill the catalog announced that the server no longer serves (or any unverified digest) is reported in `failed` and exits `1`, never silently carried and never silently dropped.
3. **Emits the dual-path pair and baseline**: writes coherent `/.well-known/ard.json` and `/.well-known/ai-catalog.json`, `/.well-known/mcp/server-card.json`, `baseline.json`, and a ready-to-commit CI workflow at `--ci`.

Try `sh examples/migrate-demo.sh` from a clone to watch `migrate` catch a dead tool, emit the dual-path pair, and pass `almanac check` cleanly afterward.
