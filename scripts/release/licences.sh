#!/bin/zsh
# Writes THIRD-PARTY.txt, the notices that go in each installer and in the app: licences.txt, our fonts' licences, and every crate's.
#   scripts/release/licences.sh            after a dependency changes
#   scripts/release/licences.sh --check    fails if it is out of date
# Fails if a crate is under a licence that about.toml doesn't allow. Needs SYNTH_TOOLS (tools.sh).
set -euo pipefail
cd "${0:A:h}/../.."
: ${SYNTH_TOOLS:?run scripts/release/tools.sh and export SYNTH_TOOLS}
R=scripts/release; new=$(mktemp -d); trap 'rm -rf "$new"' EXIT
about=("$SYNTH_TOOLS"/cargo-about/*/cargo-about)
cargo fetch --locked -q
rule=$(printf -- '-%.0s' {1..80})
"$about[1]" generate --fail --offline --locked --workspace --all-features -c $R/about.toml $R/about.hbs -o "$new/crates" 2> "$new/said" || { cat "$new/said" >&2; exit 1; }
{
  cat $R/licences.txt
  for f in crates/synth-panel/fonts/*-OFL.txt; do printf '\n%s\nThe font %s\n\n' "$rule" ${${f:t}%-OFL.txt}; cat $f; done
  cat "$new/crates"
} | sed 's/[[:space:]]*$//' > "$new/all"
if [[ "${1:-}" == --check ]]; then
  cmp -s "$new/all" THIRD-PARTY.txt || { echo "FAIL THIRD-PARTY.txt is out of date: run scripts/release/licences.sh" >&2; exit 1; }
  echo "ok   THIRD-PARTY.txt"
else cp "$new/all" THIRD-PARTY.txt; echo "wrote THIRD-PARTY.txt, $(wc -l < THIRD-PARTY.txt | tr -d ' ') lines"; fi
