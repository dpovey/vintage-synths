#!/bin/zsh
# What projects save and hosts show of every parameter: place, id, group, name, unit, steps, default, and its value and text at 41 points of its travel.
#   scripts/parameters.sh OUT.txt SYNTH...     synths, not effects, by their folder in plugins/
# Run it before and after a change to a synth's parameters, and diff the two lists. Lines may be added, but none may change, except a text that was wrong.
set -euo pipefail
(( $# > 1 )) || { sed -n 2,4p $0; exit 1; }
out=${1:A}; shift
cd "${0:A:h}/.."
source scripts/kache.sh
new=$(mktemp); trap 'rm -f $new' EXIT
LIST_PARAMETERS=1 cargo test -q -j 6 -p${^@} --lib parameter -- --nocapture --test-threads 1 2> >(grep -A9 '^error' >&2) | { grep '^PARAMETER ' || true; } > $new || exit 1
for p in $@; do
  name=$(sed -n 's/^NAME=//p' plugins/$p/bundle.env)
  grep -q "^PARAMETER $name " $new || { echo "no list for $p: is it a synth?"; exit 1; }
done
cp $new $out
echo "$(wc -l < $out) parameters"
