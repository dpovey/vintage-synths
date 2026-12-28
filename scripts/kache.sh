# Sourced by the build scripts. Compile Rust through kache (https://github.com/kunobi-ninja/kache) when it is installed,
# so worktrees share compiled crates. NO_KACHE=1 turns it off. Install: cargo install kache --locked
# clap-wrapper's C++ still compiles in each worktree: kache 2.6.1 can't cache its -fno-char8_t flag.
if [[ -z "${NO_KACHE:-}" && -z "${RUSTC_WRAPPER:-}" ]] && command -v kache >/dev/null; then
  export RUSTC_WRAPPER=kache
fi
