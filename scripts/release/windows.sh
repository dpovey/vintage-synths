#!/bin/bash
# Builds the Windows installer: every synth and effect as a VST3, the app and the pedalboard, for x64. Installs nothing.
# BOARD=no leaves the pedalboard out, as in mac.sh.
#   scripts/release/windows.sh [FOLDER]       default target/release-windows. FOLDER/out gets the installer, unsigned.
# On Windows, in Git Bash, it uses Microsoft's compiler: that is the build to release. On a Mac it uses llvm-mingw and Wine, to try the
# same steps; the name then says "trial". Needs SYNTH_TOOLS (tools.sh) and, on Windows, the Rust target x86_64-pc-windows-msvc.
# Then check what it made: scripts/release/check-windows.sh FOLDER/out
set -euo pipefail
cd "$(dirname "$0")/../.."
: "${SYNTH_TOOLS:?run scripts/release/tools.sh and export SYNTH_TOOLS}"
case "${BOARD:-yes}" in yes) apps=(-p synth-app -p synth-pedalboard) ;; no) apps=(-p synth-app) ;; *) echo "FAIL BOARD is yes or no, not $BOARD" >&2; exit 1 ;; esac
mkdir -p "${1:-target/release-windows}"; D=$(cd "${1:-target/release-windows}" && pwd)
packages=() features=
for env in plugins/*/bundle.env; do p=$(basename "$(dirname "$env")"); packages+=(-p "$p"); features+="$p/plugin,"; done

# the runtime goes in the files, so nothing else has to be installed
if [[ $(uname) == Darwin ]]; then
  target=x86_64-pc-windows-gnullvm
  export PATH="$PATH:$(echo "$SYNTH_TOOLS"/llvm-mingw/*/bin)"
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang AR_x86_64_pc_windows_gnullvm=llvm-ar
  export CC_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-clang CXX_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-clang++
  # Steinberg's SDK uses std::terminate without including it, which this C++ library doesn't forgive
  export CXXFLAGS="-DCLAP_WRAPPER_LOGLEVEL=0 -ffile-prefix-map=$HOME=/build -include exception"
  export CXXSTDLIB_x86_64_pc_windows_gnullvm=static=c++
  export RUSTFLAGS="-C target-feature=+crt-static -C link-arg=-static -L native=$(echo "$SYNTH_TOOLS"/llvm-mingw/*/x86_64-w64-mingw32/lib) --remap-path-prefix=$HOME=/build --remap-path-prefix=$D=/build/target"
else
  target=x86_64-pc-windows-msvc
  export CXXFLAGS="-DCLAP_WRAPPER_LOGLEVEL=0"
  # split at this character, since a folder's name may have a space
  s=$'\x1f'; export CARGO_ENCODED_RUSTFLAGS="-Ctarget-feature=+crt-static${s}--remap-path-prefix=$(cygpath -w "$HOME")=/build${s}--remap-path-prefix=$(cygpath -w "$PWD")=/build/synths"
fi
# the app is built by itself: it can't hold synths that have a plug-in's entry points
# a release is compiled from its sources, not from kache; and Windows can't start scripts/rustc.sh
export RUSTC_WRAPPER=
CARGO_TARGET_DIR="$D/plugins" cargo build --release --locked -j "${JOBS:-6}" "${packages[@]}" --features "$features" --target $target
CARGO_TARGET_DIR="$D/app" cargo build --release --locked -j "${JOBS:-6}" "${apps[@]}" --target $target

# what windows-package.sh makes the installer from
B="$D/built"; rm -rf "${B:?}"; mkdir -p "$B"
cp "$D/app/$target/release/synth-app.exe" "$B/Vintage Synths.exe"
[[ ${BOARD:-yes} == no ]] || cp "$D/app/$target/release/synth-pedalboard.exe" "$B/Vintage Pedalboard.exe"
for env in plugins/*/bundle.env; do . "$env"; cp "$D/plugins/$target/release/$CRATE.dll" "$B/"; done
scripts/release/windows-package.sh "$B" "$D/out"
