#!/bin/bash
# Writes the page's list, target/web/synths.json: whatever is built, by its name. web/build.sh ends with it.
set -euo pipefail
cd "$(dirname "$0")/.."
list=
for id in $(sed -nE 's/^([a-z0-9]+) = \["dep:.*/\1/p' web/engine/Cargo.toml); do
  [[ -f target/web/$id/engine.wasm ]] || continue
  # the last on the line: Mono-K78 is also an insert, by another name
  name=$(sed -nE "s/.*const NAME: &'static str = .*\"([^\"]+)\".*;.*/\1/p" plugins/$id/src/lib.rs | head -1)
  [[ -n "$name" ]] || { echo "$id has no name" >&2; exit 1; }
  list+="${list:+,}[\"$id\",\"$name\"]"
done
echo "[$list]" > target/web/synths.json
