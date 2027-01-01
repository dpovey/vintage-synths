# Sourced by validate.sh and check-windows.sh
# clap_fine NAME REPORT: no test failed. Bass-R81 may fail for one reason only: REPORT LATENCY tells the host of a new latency while it
# runs, which CLAP forbids and the Audio Unit needs (vendor/README.md). We ship no CLAP. Each failed test must have that one message.
clap_fine() {
  grep -q 'tests run, .* 0 failed' "$2" && return 0
  [[ $1 == Bass-R81 ]] && grep -q 'tests run, ' "$2" || return 1
  # a test's own line is "┌─ NAME"; a reason stands in a box that opens with "┌─" alone; the verdict comes last
  awk '/┌─ +[a-z]/ { boxes = 0; why = "" } /┌─ *$/ { boxes++; first = 1; next } first { why = $0; first = 0 }
    / tests run, / { total = $0; sub(/.* passed, /, "", total) }
    /FAILED/ { n++; if (boxes != 1 || why !~ /clap_host_latency::changed *$/) bad = 1 } END { exit bad || !n || total + 0 != n }' "$2"
}
