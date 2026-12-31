# Sourced by the build scripts: compile Rust through kache, if it is installed. A plain `cargo` in this repository does too, through scripts/rustc.sh; this is
# for a build from outside it. NO_KACHE=1 turns both off. clap-wrapper's C++ still compiles in each worktree: kache 2.6.1 can't cache its -fno-char8_t flag.
if [[ -z "${NO_KACHE:-}" && -z "${RUSTC_WRAPPER:-}" ]] && command -v kache >/dev/null; then
  export RUSTC_WRAPPER=kache
fi
