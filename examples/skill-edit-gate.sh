#!/bin/sh
# Generate a catalog that announces one MCP server and one skill, check it
# offline, then edit the published SKILL.md after generation and check
# again. The gate names the edit and exits 1. Regenerating from the edited
# skill accepts it and the check is clean again. Run from the repository
# root with
#
#     sh examples/skill-edit-gate.sh
#
# Writes only inside a temporary directory. The output captured from a real
# run is committed beside this script as skill-edit-gate.out.
set -u
cargo build --locked --quiet --bin almanac --examples || exit 2
bin="${CARGO_TARGET_DIR:-$(pwd)/target}/debug"
case "$bin" in /*) ;; *) bin="$(pwd)/$bin" ;; esac
root="$(pwd)"
tmp="$(mktemp -d)"
cd "$tmp" || exit 2
mkdir skill
cat > skill/SKILL.md <<'MD'
---
name: render
description: Render a scene from a prompt.
---

# Render

Render a scene.
MD

echo '$ almanac generate --site site --domain example.com --name Example --skill skill/SKILL.md --command fixture_server > /dev/null'
"$bin/almanac" generate --site site --domain example.com --name Example \
  --skill skill/SKILL.md --command "$bin/examples/fixture_server" > /dev/null
echo "exit $?"
echo '$ find site -type f | sort'
find site -type f | sort

echo '$ almanac check --site site'
"$bin/almanac" check --site site
echo "exit $?"

echo "\$ echo 'Edited after generation.' >> site/skills/render/SKILL.md"
echo 'Edited after generation.' >> site/skills/render/SKILL.md
echo '$ almanac check --site site'
"$bin/almanac" check --site site
echo "exit $?"
echo '$ almanac check --site site --fail-at critical > /dev/null'
"$bin/almanac" check --site site --fail-at critical > /dev/null
echo "exit $?"

echo '$ cp site/skills/render/SKILL.md skill/SKILL.md'
cp site/skills/render/SKILL.md skill/SKILL.md
echo '$ almanac generate --site site --domain example.com --name Example --skill skill/SKILL.md --command fixture_server > /dev/null'
"$bin/almanac" generate --site site --domain example.com --name Example \
  --skill skill/SKILL.md --command "$bin/examples/fixture_server" > /dev/null
echo "exit $?"
echo '$ almanac check --site site'
"$bin/almanac" check --site site
echo "exit $?"

cd "$root" && rm -rf "$tmp"
