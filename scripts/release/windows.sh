#!/bin/bash
# Builds the Windows installer: every synth and effect as a VST3 and a CLAP, and the app, for x64. Installs nothing.
#   scripts/release/windows.sh [FOLDER]       default target/release-windows. FOLDER/out gets the installer.
# On Windows, in Git Bash, it uses Microsoft's compiler: that is the build to release. On a Mac it uses llvm-mingw and Wine, to try the
# same steps; the name then says "trial". Needs SYNTH_TOOLS (tools.sh) and, on Windows, the Rust target x86_64-pc-windows-msvc.
# Then check what it made: scripts/release/check-windows.sh FOLDER/out
set -euo pipefail
cd "$(dirname "$0")/../.."
: "${SYNTH_TOOLS:?run scripts/release/tools.sh and export SYNTH_TOOLS}"
mkdir -p "${1:-target/release-windows}"; D=$(cd "${1:-target/release-windows}" && pwd) OUT=; OUT="$D/out"
version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\([0-9.]*\)".*/\1/p' Cargo.toml)
packages=() features=
for env in plugins/*/bundle.env; do p=$(basename "$(dirname "$env")"); packages+=(-p "$p"); features+="$p/plugin,"; done

# the runtime goes in the files, so nothing else has to be installed
if [[ $(uname) == Darwin ]]; then
  target=x86_64-pc-windows-gnullvm trial=-trial
  export PATH="$PATH:$(echo "$SYNTH_TOOLS"/llvm-mingw/*/bin)"
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang AR_x86_64_pc_windows_gnullvm=llvm-ar
  export CC_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-clang CXX_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-clang++
  # Steinberg's SDK uses std::terminate without including it, which this C++ library doesn't forgive
  export CXXFLAGS="-DCLAP_WRAPPER_LOGLEVEL=0 -ffile-prefix-map=$HOME=/build -include exception"
  export CXXSTDLIB_x86_64_pc_windows_gnullvm=static=c++
  export RUSTFLAGS="-C target-feature=+crt-static -C link-arg=-static -L native=$(echo "$SYNTH_TOOLS"/llvm-mingw/*/x86_64-w64-mingw32/lib) --remap-path-prefix=$HOME=/build --remap-path-prefix=$D=/build/target"
else
  target=x86_64-pc-windows-msvc trial=
  export CXXFLAGS="-DCLAP_WRAPPER_LOGLEVEL=0"
  # split at this character, since a folder's name may have a space
  s=$'\x1f'; export CARGO_ENCODED_RUSTFLAGS="-Ctarget-feature=+crt-static${s}--remap-path-prefix=$(cygpath -w "$HOME")=/build${s}--remap-path-prefix=$(cygpath -w "$PWD")=/build/synths"
fi
# the app is built by itself: it can't hold synths that have a plug-in's entry points
CARGO_TARGET_DIR="$D/plugins" cargo build --release --locked -j "${JOBS:-6}" "${packages[@]}" --features "$features" --target $target
CARGO_TARGET_DIR="$D/app" cargo build --release --locked -j "${JOBS:-6}" -p synth-app --target $target

rm -rf "${OUT:?}"; mkdir -p "$OUT/files"
cp "$D/app/$target/release/synth-app.exe" "$OUT/files/Vintage Synths.exe"
cp app/icon/icon.ico "$OUT/files/"
{ cat LICENSE; printf '\n\n'; cat THIRD-PARTY.txt; } > "$OUT/files/Licences.txt"; cp LICENSE "$OUT/files/LICENSE.txt"
# the lists of synths and effects for windows.iss
for env in plugins/*/bundle.env; do
  unset KIND; . "$env"
  cp "$D/plugins/$target/release/$CRATE.dll" "$OUT/files/"
  [[ ${KIND:-synth} == synth ]] && group=synths || group=effects
  echo "Name: $group\\$CRATE; Description: \"$NAME\"; Types: full" >> "$OUT/files/components-$group.iss"
  echo "Name: $group\\$CRATE\\vst3; Description: \"VST® 3\"; Types: full" >> "$OUT/files/components-$group.iss"
  echo "Name: $group\\$CRATE\\clap; Description: \"CLAP\"; Types: full" >> "$OUT/files/components-$group.iss"
  # {autocf} is Common Files for everyone, or the user's own Programs\Common
  cat >> "$OUT/files/files.iss" <<X
Source: "$CRATE.dll"; DestDir: "{autocf}\\VST3\\$NAME.vst3\\Contents\\x86_64-win"; DestName: "$NAME.vst3"; Components: $group\\$CRATE\\vst3; Flags: ignoreversion
Source: "$CRATE.dll"; DestDir: "{autocf}\\CLAP"; DestName: "$NAME.clap"; Components: $group\\$CRATE\\clap; Flags: ignoreversion
X
done
cat "$OUT/files/components-synths.iss" <(echo 'Name: effects; Description: "Effects and vocoder"; Types: full') "$OUT/files/components-effects.iss" > "$OUT/files/components.iss"
cp scripts/release/windows.iss "$OUT/files/setup.iss"
name="vintage-synths-$version-windows$trial-unsigned"
args=("/DVersion=$version" "/F$name" "/O.." /Qp setup.iss)
if [[ -n $trial ]]; then
  export WINEPREFIX="$SYNTH_TOOLS/wineprefix" WINEDEBUG=-all WINEDLLOVERRIDES=winemenubuilder.exe=
  (cd "$OUT/files" && "$(echo "$SYNTH_TOOLS"/wine/*/Contents/Resources/wine/bin/wine)" 'C:\InnoSetup\ISCC.exe' "${args[@]}" 2>/dev/null)
else (cd "$OUT/files" && MSYS2_ARG_CONV_EXCL='*' "$SYNTH_TOOLS/InnoSetup/ISCC.exe" "${args[@]}"); fi
(cd "$OUT" && $([[ -n $trial ]] && echo shasum -a 256 || echo sha256sum) "$name.exe" > "$name.exe.sha256")
echo "UNSIGNED: Windows will warn whoever opens it."
echo "made $OUT/$name.exe, $(( $(wc -c < "$OUT/$name.exe") / 1000000 )) MB"
