# Sourced by validate.sh and check-windows.sh
# clap_fine NAME REPORT: a plug-in was tested, and no test failed, or only as said here, each with that message, whole, and no other. We ship no CLAP.
# - Bass-R81 and Organ-H55 tell the host of a new latency while they run, with REPORT LATENCY and the cabinet's switch, which CLAP forbids and the
#   Audio Unit needs (vendor/README.md).
# - Chorus-R79 has two controls. What clap-validator draws for them, the same each time, is what they stand at, so it finds that nothing changed (F-1576).
#   If flush() itself broke, it would say the same, so for Chorus-R79 these two tests tell nothing; the other plug-ins share that code, and pass them.
clap_fine() {
  # a file without a plug-in has no failures either
  grep -q '┌─ Plugin[[:space:]]*$' "$2" && grep -q 'tests run, ' "$2" || return 1
  grep -q 'tests run, .* 0 failed' "$2" && return 0
  local test why
  case $1 in
    Bass-R81 | Organ-H55) test='.' why='^clap_host_latency::changed Must only be called within .clap_plugin::activate.$' ;;
    Chorus-R79) test='^param-set-(events|no-cookies)$' why='^After calling .clap_plugin_params::flush..., the parameter values did not change$' ;;
    *) return 1 ;;
  esac
  # a test's own line is "┌─ NAME"; a reason stands in a box that opens with "┌─" alone and closes with "└──"; the verdict comes last
  awk -v test="$test" -v fine="$why" '{ sub(/[ \r]+$/, "") } /┌─ +[a-z]/ { boxes = 0; why = ""; name = $NF; next } /┌─$/ { boxes++; open = 1; next } /└──$/ { open = 0; next }
    open { gsub(/│/, ""); gsub(/^ +| +$/, ""); why = why (why == "" ? "" : " ") $0; next }
    / tests run, / { total = $0; sub(/.* passed, /, "", total) }
    /FAILED/ { n++; if (boxes != 1 || name !~ test || why !~ fine) bad = 1 } END { exit bad || !n || total + 0 != n }' "$2"
}
