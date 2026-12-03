#!/bin/sh
# Migrate a legacy-only site whose ai-catalog.json claims one tool the
# server no longer serves, then gate the migrated site live.
# Run from the repository root. Writes only inside a temporary directory.
set -u
cargo build --locked --quiet --bin almanac --examples || exit 2
bin="${CARGO_TARGET_DIR:-$(pwd)/target}/debug"
case "$bin" in /*) ;; *) bin="$(pwd)/$bin" ;; esac
tmp="$(mktemp -d)"
root="$(pwd)"
cd "$tmp" || exit 2
mkdir -p site/.well-known
cat > site/.well-known/ai-catalog.json <<'JSON'
{
  "host": {"displayName": "Example", "domain": "example.com"},
  "entries": [
    {
      "identifier": "urn:air:example.com:mcp:telorama",
      "displayName": "telorama",
      "type": "application/mcp-server-card+json",
      "url": "https://example.com/.well-known/mcp/server-card.json",
      "description": "The telorama MCP server.",
      "capabilities": ["validate_scene", "inspect_traces", "render_scene",
        "session_run", "session_frames", "scene_panel_detail",
        "incident_scene", "vanished_tool"],
      "representativeQueries": ["What can telorama do",
        "Use telorama to complete a task"],
      "version": "0.1.0"
    }
  ]
}
JSON

echo "$ ls site/.well-known"
ls site/.well-known

echo "$ almanac migrate --site site --ci ci/almanac.yml --command fixture_server"
"$bin/almanac" migrate --site site --ci ci/almanac.yml \
  --command "$bin/examples/fixture_server"
echo "exit $?"

echo "$ ls site site/.well-known"
ls site site/.well-known

echo "$ grep -c vanished_tool site/.well-known/ard.json"
grep -c vanished_tool site/.well-known/ard.json

echo "$ cat ci/almanac.yml"
cat ci/almanac.yml

echo "$ almanac check --site site --command fixture_server"
"$bin/almanac" check --site site --command "$bin/examples/fixture_server"
echo "exit $?"

cd "$root" && rm -rf "$tmp"
