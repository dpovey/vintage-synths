# Sourced by validate.sh and check-windows.sh
# clap_fine NAME REPORT: no test failed, or only as said here, with no other message. We ship no CLAP.
# - Bass-R81 and Organ-H55 tell the host of a new latency while they run, with REPORT LATENCY and the cabinet's switch, which CLAP forbids and the
#   Audio Unit needs (vendor/README.md).
# - Chorus-R79 has two controls. What clap-validator draws for them, the same each time, is what they stand at, so it finds that nothing changed (F-1576).
clap_fine() {
  grep -q 'tests run, .* 0 failed' "$2" && return 0
  local test why
  case $1 in
    Bass-R81 | Organ-H55) test='.' why='clap_host_latency::changed *$' ;;
    Chorus-R79) test='^param-set-(events|no-cookies)$' why='After calling .clap_plugin_params::flush..., the parameter *$' ;;
    *) return 1 ;;
  esac
  grep -q 'tests run, ' "$2" || return 1
  # a test's own line is "┌─ NAME"; a reason stands in a box that opens with "┌─" alone; the verdict comes last
  awk -v test="$test" -v fine="$why" '/┌─ +[a-z]/ { boxes = 0; why = ""; name = $NF } /┌─ *$/ { boxes++; first = 1; next } first { why = $0; first = 0 }
    / tests run, / { total = $0; sub(/.* passed, /, "", total) }
    /FAILED/ { n++; if (boxes != 1 || name !~ test || why !~ fine) bad = 1 } END { exit bad || !n || total + 0 != n }' "$2"
}
