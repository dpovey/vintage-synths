#!/bin/sh
# cargo starts rustc through this (.cargo/config.toml). With kache (https://github.com/kunobi-ninja/kache), worktrees share compiled crates; without it, or
# with NO_KACHE=1, this is plain rustc. Install: cargo install kache --locked
[ -z "$NO_KACHE" ] && command -v kache > /dev/null && exec kache "$@"
exec "$@"
