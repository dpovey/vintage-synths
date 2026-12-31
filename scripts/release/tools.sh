#!/bin/bash
# Fetches the tools that build, check and package a release, at the versions in tools.txt, into one folder. Nothing is installed outside it.
#   scripts/release/tools.sh FOLDER        about 6 GB on a Mac; then export SYNTH_TOOLS=FOLDER
# ONLY=innosetup fetches that one alone.
# Run it again to go on after a failure: what is already there is kept. To undo it, delete the folder.
# On a Mac it also needs Xcode's command line tools, git, python3, Rosetta (for Wine) and rustup, to which it adds three targets. On Windows
# it runs in Git Bash, with Visual Studio's C++ tools and CMake.
set -euo pipefail
(( $# == 1 )) || { sed -n '2,7s/^# \{0,1\}//p' "$0"; exit 1; }
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1/dl"; cd "$1"; T=$(pwd)
[[ $(uname) == Darwin ]] && os=mac || os=windows
[[ $os == mac ]] && untar=bsdtar sha="shasum -a 256" || untar=/c/Windows/System32/tar.exe sha=sha256sum

# NAME SHA-256 ADDRESS: download, check and unpack into NAME
get() {
  [[ -e "$1/.done" ]] && return
  local f="dl/${3##*/}" inner
  sum() { [[ $($sha "$f" 2>/dev/null | cut -c1-64) == "$1" ]]; }
  sum "$2" || curl -fsSL --retry 3 -o "$f" "$3"
  sum "$2" || { echo "FAIL $f is not the file expected" >&2; return 1; }
  rm -rf "${1:?}"; mkdir -p "$1"
  case $f in
    *.exe) cp "$f" "$1/" ;;
    *) $untar -xf "$f" -C "$1"
      # some have a second one inside
      for inner in "$1"/*.tar.gz "$1"/*.zip; do [[ ! -f $inner ]] || $untar -xf "$inner" -C "$1"; done ;;
  esac
  touch "$1/.done"; echo "ok   $1"
}

# Steinberg's validator, from their SDK
validator() {
  [[ -x vst3-validator || -x vst3-validator.exe ]] && return
  local cmake=cmake
  if [[ $os == mac ]]; then
    [[ -x cmake/bin/cmake ]] || { python3 -m venv cmake; cmake/bin/pip -q install cmake==4.2.1; }
    cmake=cmake/bin/cmake
    # the SDK asks Xcode for its version, which the command line tools can't say
    export XCODE_VERSION=16; set -- -DXCODE_VERSION=16 "-DCMAKE_OSX_ARCHITECTURES=arm64;x86_64"
  fi
  if [[ ! -e vst3sdk/.done ]]; then
    rm -rf vst3sdk
    git clone -q --depth 1 -b v3.8.1_build_84 https://github.com/steinbergmedia/vst3sdk
    git -C vst3sdk submodule update -q --init --depth 1 base cmake pluginterfaces public.sdk
    touch vst3sdk/.done
  fi
  $cmake -S vst3sdk -B vst3sdk/build -DCMAKE_BUILD_TYPE=Release -DSMTG_ENABLE_VSTGUI_SUPPORT=OFF -DSMTG_ENABLE_VST3_PLUGIN_EXAMPLES=OFF \
    -DSMTG_CREATE_PLUGIN_LINK=OFF "$@"
  $cmake --build vst3sdk/build --config Release --target validator -j 6
  cp "$(find vst3sdk/build/bin -name validator -type f -o -name validator.exe -type f | head -1)" "vst3-validator$([[ $os == mac ]] || echo .exe)"
}

ids=() bad=0
while read -r on name sum url; do
  [[ $on == both || $on == "$os" ]] || continue
  [[ -z ${ONLY:-} || $ONLY == "$name" ]] || continue
  get "$name" "$sum" "$url" & ids+=($!)
done < <(grep -v '^#' "$here/tools.txt")
[[ -n ${ONLY:-} ]] || { validator > dl/validator.txt 2>&1 & ids+=($!); }
for i in "${ids[@]}"; do wait "$i" || bad=1; done
[[ -n ${ONLY:-} || -e vst3-validator || -e vst3-validator.exe ]] || tail -20 dl/validator.txt
(( bad == 0 ))

# Inno Setup is a Windows program: on a Mac it goes in a Windows folder of Wine's own
quietly=(/VERYSILENT /SUPPRESSMSGBOXES /CURRENTUSER /NOICONS)
if [[ $os == mac ]]; then
  export WINEPREFIX="$T/wineprefix" WINEDEBUG=-all WINEDLLOVERRIDES=winemenubuilder.exe=   # no shortcuts on the Mac
  wine=$(echo wine/*/Contents/Resources/wine/bin/wine)
  if [[ ! -e "$WINEPREFIX/drive_c/InnoSetup/ISCC.exe" ]]; then
    "$wine" wineboot -i >/dev/null 2>&1
    "$wine" innosetup/innosetup-*.exe "${quietly[@]}" '/DIR=C:\InnoSetup' >/dev/null 2>&1
    [[ -e "$WINEPREFIX/drive_c/InnoSetup/ISCC.exe" ]] || { echo "FAIL Inno Setup did not install" >&2; exit 1; }
  fi
  rustup target add aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-gnullvm >/dev/null 2>&1
elif [[ ! -e InnoSetup/ISCC.exe ]]; then
  MSYS2_ARG_CONV_EXCL='*' innosetup/innosetup-*.exe "${quietly[@]}" "/DIR=$(cygpath -w "$T/InnoSetup")"
  [[ -e InnoSetup/ISCC.exe ]] || { echo "FAIL Inno Setup did not install" >&2; exit 1; }
fi
echo "ok   tools in $T; now: export SYNTH_TOOLS='$T'"
