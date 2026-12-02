#!/bin/sh
# Generate a catalog from the stdio fixture server and validate it
# clean, then point its entry at another domain on the ARD path only
# and validate again. Run from the repository root. Writes only
# inside a temporary directory.
set -u
cargo build --locked --quiet --bin almanac --examples || exit 2
bin="${CARGO_TARGET_DIR:-$(pwd)/target}/debug"
site="$(mktemp -d)/site"

echo "$ almanac generate --site site --domain example.com --name Example --command fixture_server"
"$bin/almanac" generate --site "$site" --domain example.com --name Example \
  --command "$bin/examples/fixture_server" > /dev/null
echo "exit $?"

echo "$ almanac validate --site site"
"$bin/almanac" validate --site "$site"
echo "exit $?"

echo "$ sed -i.bak 's/urn:air:example.com:/urn:air:other.example:/' site/.well-known/ard.json"
sed -i.bak 's/urn:air:example.com:/urn:air:other.example:/' "$site/.well-known/ard.json"
rm -f "$site/.well-known/ard.json.bak"

echo "$ almanac validate --site site"
"$bin/almanac" validate --site "$site"
echo "exit $?"

rm -rf "$(dirname "$site")"
