#!/bin/bash
# Installs, checks and uninstalls the Windows installer that windows.sh made, on Windows (in Git Bash) or, on a Mac, under Wine.
#   scripts/release/check-windows.sh FOLDER/out        needs SYNTH_TOOLS (tools.sh)
# Each installed plug-in goes through clap-validator, scripts/formats.cpp and scripts/winhost.c, and on Windows through Steinberg's
# validator and pluginval too; three go through scripts/vst3view.cpp. Then the app opens every panel, scripts/winapp.c works its window, and the pedalboard draws every pedal.
# CABLE=1, where VB-CABLE is installed: the pedalboard also plays through it. On Windows this uses the real
# folders of whoever runs it: use a computer that has none of these synths, such as GitHub's.
# Unless its name says "unsigned", every program in it must carry the signature of windows-signer.txt, or of CERT=THUMBPRINT for a test.
set -euo pipefail
cd "$(dirname "$0")/../.."
: "${SYNTH_TOOLS:?run scripts/release/tools.sh and export SYNTH_TOOLS}"
mkdir -p "$1"; OUT=$(cd "$1" && pwd); L="$OUT/checks"; rm -rf "${L:?}"; mkdir -p "$L"
V=vendor/clap-wrapper/external
if [[ $(uname) == Darwin ]]; then
  export WINEPREFIX="$L/prefix" WINEDEBUG=-all WINEDLLOVERRIDES=winemenubuilder.exe=
  wine=$(echo "$SYNTH_TOOLS"/wine/*/Contents/Resources/wine/bin/wine)
  bin=$(echo "$SYNTH_TOOLS"/llvm-mingw/*/bin)
  "$wine" wineboot -i >/dev/null 2>&1
  win() { "$wine" "$@" 2>/dev/null | tr -d '\r'; return "${PIPESTATUS[0]}"; }
  C="$WINEPREFIX/drive_c"; native() { echo "Z:$1" | tr / '\\'; }
  user="$C/users/$(id -un)"
  "$bin/x86_64-w64-mingw32-clang++" -std=c++17 -O1 -static -Wno-format-security -include exception -I $V/clap/include -I $V/vst3sdk scripts/formats.cpp -o "$L/formats.exe" -lole32
  "$bin/x86_64-w64-mingw32-clang++" -std=c++17 -O1 -static -Wno-pragma-pack -include exception -I $V/vst3sdk scripts/vst3view.cpp -o "$L/vst3view.exe" -lole32 -lopengl32 -lgdi32 -luser32
  "$bin/x86_64-w64-mingw32-clang" -O1 -I $V/clap/include scripts/winhost.c -o "$L/winhost.exe" -lopengl32 -lgdi32 -luser32
  "$bin/x86_64-w64-mingw32-clang" -O1 -D_WIN32_WINNT=0x0A00 scripts/winapp.c -o "$L/winapp.exe" -luser32
  at_once=6
else
  win() { MSYS2_ARG_CONV_EXCL='*' "$@" 2>&1 | tr -d '\r'; return "${PIPESTATUS[0]}"; }
  C=/c; native() { cygpath -w "$1"; }
  user=$(cygpath "$USERPROFILE")
  cl=(cl /nologo /O1 /MT /D_CRT_SECURE_NO_WARNINGS "/Fo$(cygpath -w "$L")\\")
  export MSYS2_ARG_CONV_EXCL='*'
  "${cl[@]}" /std:c++17 /EHsc /I$V/clap/include /I$V/vst3sdk scripts/formats.cpp "/Fe$(cygpath -w "$L/formats.exe")" ole32.lib > "$L/cl.txt" || { cat "$L/cl.txt"; exit 1; }
  "${cl[@]}" /std:c++17 /EHsc /I$V/vst3sdk scripts/vst3view.cpp "/Fe$(cygpath -w "$L/vst3view.exe")" ole32.lib opengl32.lib gdi32.lib user32.lib >> "$L/cl.txt" || { cat "$L/cl.txt"; exit 1; }
  "${cl[@]}" /std:c11 /I$V/clap/include scripts/winhost.c "/Fe$(cygpath -w "$L/winhost.exe")" opengl32.lib gdi32.lib user32.lib >> "$L/cl.txt" || { cat "$L/cl.txt"; exit 1; }
  "${cl[@]}" /std:c11 /D_WIN32_WINNT=0x0A00 scripts/winapp.c "/Fe$(cygpath -w "$L/winapp.exe")" user32.lib >> "$L/cl.txt" || { cat "$L/cl.txt"; exit 1; }
  unset MSYS2_ARG_CONV_EXCL
  at_once=3
fi
exe=$(cd "$OUT" && echo vintage-synths-*-windows*.exe)
bad=0; say() { [[ $1 == ok ]] || bad=1; printf '%-4s %s\n' "$1" "$2"; }
names=(); for env in plugins/*/bundle.env; do . "$env"; names+=("$NAME"); done
n=${#names[@]}
# how many of ours are there: VST3, CLAP, apps. No version after 0.3.0 has a CLAP, and it removes the older one's
there() { local a b c=0; a=$(find "$1/VST3" -name '*.vst3' -type f 2>/dev/null | wc -l); b=$(find "$1/CLAP" -name '*.clap' ! -name 'Not ours.clap' 2>/dev/null | wc -l); [[ ! -f "$2/Vintage Synths.exe" ]] || c=1; [[ ! -f "$2/Vintage Pedalboard.exe" ]] || c=$((c + 1)); echo $((a)) $((b)) $c; }
quiet=(/VERYSILENT /SUPPRESSMSGBOXES /NORESTART)
# what Windows shows of a file under Properties: the product and its version
version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\([0-9.]*\)".*/\1/p' Cargo.toml)
details() {
  [[ $C == /c ]] || return 0
  local got; got=$(powershell -NoProfile -Command "\$v = (Get-Item -LiteralPath '$(native "$1")').VersionInfo; \$v.ProductName.Trim() + ' ' + \$v.ProductVersion.Trim() + ' ' + \$v.FileVersion.Trim()" | tr -d '\r') || true
  # the installer and its uninstaller have the project's name, the programs and plug-ins the first app's
  local product="Vintage Synths" file=$version; case ${1##*/} in "$exe"|unins000.exe) product="Vintage Sims" ;; esac
  # Inno Setup gives the uninstaller a file version of its own, such as 51.1056.0.0
  [[ ${1##*/} != unins000.exe ]] || file=${got##* }
  [[ $got == "$product $version $file" ]] || { echo "     $1 says: $got"; return 1; }
}
gone() { local i; for i in 1 2 3 4 5 6 7 8 9 10; do [[ $(there "$1" "$2") == "0 0 0" && ! -e "$2" ]] && return 0; sleep 1; done; return 1; }

old() { mkdir -p "$1/CLAP"; echo old > "$1/CLAP/${names[0]}.clap"; echo theirs > "$1/CLAP/Not ours.clap"; }
theirs() { [[ -f "$1/CLAP/Not ours.clap" ]] && say ok "an older CLAP of ours is removed, another maker's stays" || say FAIL "another maker's CLAP is gone"; rm -f "$1/CLAP/Not ours.clap"; }

# for one user, and gone again
mine="$user/AppData/Local/Programs"; old "$mine/Common"
win "$OUT/$exe" "${quiet[@]}" /CURRENTUSER > "$L/install.txt" || say FAIL "installing for one user"
[[ $(there "$mine/Common" "$mine/Vintage Synths") == "$n 0 2" ]] && say ok "installed for one user" || say FAIL "for one user: $(there "$mine/Common" "$mine/Vintage Synths")"; theirs "$mine/Common"
win "$mine/Vintage Synths/unins000.exe" "${quiet[@]}" > "$L/uninstall.txt" || true
gone "$mine/Common" "$mine/Vintage Synths" && say ok "uninstalled for one user" || say FAIL "left behind for one user: $(there "$mine/Common" "$mine/Vintage Synths")"
# one synth
win "$OUT/$exe" "${quiet[@]}" /CURRENTUSER '/COMPONENTS=synths\monor82' >> "$L/install.txt" || say FAIL "installing one synth"
[[ $(there "$mine/Common" "$mine/Vintage Synths") == "1 0 0" ]] && say ok "installed one synth" || say FAIL "one synth: $(there "$mine/Common" "$mine/Vintage Synths")"
win "$mine/Vintage Synths/unins000.exe" "${quiet[@]}" >> "$L/uninstall.txt" || true
gone "$mine/Common" "$mine/Vintage Synths" || say FAIL "left behind after one synth"
# for everyone
all="$C/Program Files"; old "$all/Common Files"
win "$OUT/$exe" "${quiet[@]}" /ALLUSERS >> "$L/install.txt" || say FAIL "installing for everyone"
[[ $(there "$all/Common Files" "$all/Vintage Synths") == "$n 0 2" ]] && say ok "installed for everyone" || say FAIL "for everyone: $(there "$all/Common Files" "$all/Vintage Synths")"; theirs "$all/Common Files"
[[ -f "$all/Vintage Synths/Licences.txt" ]] && say ok "licences" || say FAIL "no licences"

if [[ $exe != *-unsigned.exe ]]; then
  signer=${CERT:-$(cat scripts/release/windows-signer.txt)}
  programs=("$OUT/$exe" "$all/Vintage Synths/Vintage Synths.exe" "$all/Vintage Synths/Vintage Pedalboard.exe" "$all/Vintage Synths/unins000.exe")
  while IFS= read -r f; do programs+=("$f"); done < <(find "$all/Common Files/VST3" -name '*.vst3' -type f)
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release/signatures.ps1 "$signer" "${programs[@]}" > "$L/signatures.txt" && (( ${#programs[@]} == n + 4 )) \
    && say ok "${#programs[@]} signatures and their times" || { say FAIL "signatures"; cat "$L/signatures.txt"; }
fi

mesa=
# without dxil.dll Mesa ends the program instead of drawing
if [[ -n "${SOFTWARE_OPENGL:-}" ]]; then mesa=1; cp "$SYNTH_TOOLS"/mesa/x64/{opengl32,libgallium_wgl,dxil}.dll "$L/"; cp "$SYNTH_TOOLS"/mesa/x64/{opengl32,libgallium_wgl,dxil}.dll "$all/Vintage Synths/"; fi
source scripts/release/clap-fine.sh
one() {
  local vst="$all/Common Files/VST3/$1.vst3" clap="$L/$1.clap" f="$L/$1"
  # the installed file is a CLAP as well, by another name
  cp "$vst/Contents/x86_64-win/$1.vst3" "$clap"
  details "$vst/Contents/x86_64-win/$1.vst3" || echo "FAIL the name and version of $1"
  win "$L/formats.exe" "$(native "$vst/Contents/x86_64-win/$1.vst3")" --ids > "$f.formats.txt" && echo "ok   formats $1" || echo "FAIL formats $1"
  win "$(find "$SYNTH_TOOLS/clap-validator-win" -name clap-validator.exe | head -1)" validate "$(native "$clap")" | sed $'s/\x1b\\[[0-9;]*m//g' > "$f.clap.txt" || true
  clap_fine "$1" "$f.clap.txt" && echo "ok   clap $1" || echo "FAIL clap $1"
  win "$L/winhost.exe" "$(native "$clap")" "$(native "$f.bmp")" > "$f.winhost.txt" && echo "ok   winhost $1" || echo "FAIL winhost $1, exit $?: $(tail -1 "$f.winhost.txt")"
  win "$L/winhost.exe" "$(native "$clap")" "$(native "$f.none.bmp")" no-context > "$f.no-opengl.txt" && echo "ok   without OpenGL $1" || echo "FAIL without OpenGL $1, exit $?: $(tail -1 "$f.no-opengl.txt")"
  if [[ $C == /c ]]; then
    win "$SYNTH_TOOLS/vst3-validator.exe" "$(native "$vst")" > "$f.vst3.txt" || true
    grep -q ' 0 tests failed' "$f.vst3.txt" && echo "ok   vst3 $1" || echo "FAIL vst3 $1"
    win "$SYNTH_TOOLS/pluginval-win/pluginval.exe" --strictness-level 10 --timeout-ms 600000 --validate "$(native "$vst")" > "$f.pluginval.txt" || true
    grep -q '^SUCCESS' "$f.pluginval.txt" && echo "ok   pluginval $1" || echo "FAIL pluginval $1"
  fi
  return 0
}
running=()
for name in "${names[@]}"; do
  if (( ${#running[@]} >= at_once )); then wait "${running[0]}" || true; running=("${running[@]:1}"); fi
  one "$name" > "$L/$name.said.txt" 2>&1 & running+=($!)
done
wait
cat "$L"/*.said.txt | sort; ! grep -q '^FAIL' "$L"/*.said.txt || bad=1
per=4; (( $(cat "$L"/*.said.txt | grep -c '^ok') >= n * per )) || bad=1
# a panel taken out of its place and put back: the wrapper's part of it is the same in all
for name in "${names[@]:0:3}"; do
  win "$L/vst3view.exe" "$(native "$all/Common Files/VST3/$name.vst3/Contents/x86_64-win/$name.vst3")" > "$L/$name.vst3view.txt" && { say ok "the VST3's panel put back: $name"; grep '^skip' "$L/$name.vst3view.txt" || true; } || { say FAIL "the VST3's panel put back: $name"; cat "$L/$name.vst3view.txt"; }
done
app="$all/Vintage Synths/Vintage Synths.exe"; board="$all/Vintage Synths/Vintage Pedalboard.exe"
details "$app" && details "$board" && details "$OUT/$exe" && details "$all/Vintage Synths/unins000.exe" && say ok "names and versions" || say FAIL "the name and version of an app, the installer or the uninstaller"
win "$app" --silent --data "$(native "$L/app")" --tour --for 30 > "$L/app.txt" || true
grep -q '^peak' "$L/app.txt" && say ok "the app opened every panel" || say FAIL "the app"
mkdir -p "$L/winapp" "$L/winapp-synth"; { win "$L/winapp.exe" "$(native "$app")" "$(native "$L/winapp-synth")" monom70 && win "$L/winapp.exe" "$(native "$app")" "$(native "$L/winapp")"; } > "$L/winapp.txt" && say ok "the app's window" || { say FAIL "the app's window"; cat "$L/winapp.txt"; }
# the pedalboard: every pedal drawn, with sound devices that don't exist
win "$board" --made-up --background --data "$(native "$L/board")" --every --picture "$(native "$L/board.png")" --for 8 > "$L/board.txt" || true
re='load ([0-9.]+) %, ([0-9]+) of ([0-9]+) panels drawn'
[[ $(cat "$L/board.txt") =~ $re && ${BASH_REMATCH[2]} == "${BASH_REMATCH[3]}" && ${BASH_REMATCH[3]} -gt 0 && -s "$L/board.png" ]] && say ok "the pedalboard: ${BASH_REMATCH[0]}" || { say FAIL "the pedalboard"; cat "$L/board.txt"; }
# and with Windows' own sound: a virtual cable joins an output to an input. Its output shares the mixer, its input is taken alone up to 256
if [[ -n "${CABLE:-}" ]]; then
  for n in 64 256 512; do
    f="$L/cable-$n.txt"
    # a gap or two in 20 s are this shared computer's: another program had them there too (F-2065). What was wrong with ours mostly made 11 and more
    for _ in 1 2; do
      win "$board" --cable "CABLE Output" "CABLE Input" --frames $n --for 20 > "$f" || true
      grep -q 'clicks took.* with [0-2] breaks' "$f" && break
    done
    grep -q 'clicks took.* with [0-2] breaks' "$f" && say ok "sound by cable, $n: $(tail -1 "$f")" || { say FAIL "sound by cable, $n"; cat "$f"; }
  done
fi

[[ -z $mesa ]] || rm -f "$all/Vintage Synths/"{opengl32,libgallium_wgl,dxil}.dll
win "$all/Vintage Synths/unins000.exe" "${quiet[@]}" >> "$L/uninstall.txt" || true
gone "$all/Common Files" "$all/Vintage Synths" && say ok "uninstalled for everyone" || say FAIL "left behind for everyone: $(there "$all/Common Files" "$all/Vintage Synths")"
(( bad == 0 )) && echo "all passed" || { echo "some failed: see $L"; exit 1; }
