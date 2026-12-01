#!/bin/sh
# Generate a catalog from the stdio fixture server, check it clean,
# then check it against the renamed twin and watch the gate fail.
# Run from the repository root. Writes only inside a temporary directory.
set -u
cargo build --locked --quiet --bin almanac --examples || exit 2
bin="${CARGO_TARGET_DIR:-$(pwd)/target}/debug"
site="$(mktemp -d)/site"

echo "$ almanac generate --site site --domain example.com --name Example --command fixture_server"
"$bin/almanac" generate --site "$site" --domain example.com --name Example \
  --command "$bin/examples/fixture_server"
echo "exit $?"

echo "$ almanac check --site site --command fixture_server"
"$bin/almanac" check --site "$site" --command "$bin/examples/fixture_server"
echo "exit $?"

echo "$ almanac check --site site --command fixture_server_renamed"
"$bin/almanac" check --site "$site" --command "$bin/examples/fixture_server_renamed"
echo "exit $?"

rm -rf "$(dirname "$site")"
