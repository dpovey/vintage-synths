#!/bin/bash
# Makes the Windows installer from the built files. It compiles nothing, so the job that can sign runs it alone.
#   scripts/release/windows-package.sh BUILT OUT    BUILT holds the app, the pedalboard unless it is to be left out, and each CRATE.dll, from windows.sh; OUT is made anew
# It takes only the files it knows from BUILT; everything else comes from this repository. Needs SYNTH_TOOLS (tools.sh).
# CERT=THUMBPRINT signs, on Windows: the plug-ins and the apps, then the uninstaller and the installer. The certificate must be in
# the user's store, where certum.py puts it. TEST=1 says in the name that the certificate is a stand-in.
set -euo pipefail
cd "$(dirname "$0")/../.."
: "${SYNTH_TOOLS:?run scripts/release/tools.sh and export SYNTH_TOOLS}"
built=$(cd "$1" && pwd); rm -rf "${2:?}"; mkdir -p "$2/files"; OUT=$(cd "$2" && pwd); F="$OUT/files"
version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\([0-9.]*\)".*/\1/p' Cargo.toml)
[[ $(uname) == Darwin ]] && trial=-trial || trial=
[[ -z ${CERT:-} || $CERT =~ ^[0-9A-F]{40}$ && -z $trial ]] || { echo "CERT must be 40 digits and capitals A to F, and signing needs Windows" >&2; exit 1; }

programs=("Vintage Synths.exe"); board=()
[[ ! -f "$built/Vintage Pedalboard.exe" ]] || { programs+=("Vintage Pedalboard.exe"); board=(/DBoard); }
for p in "${programs[@]}"; do cp "$built/$p" "$F/"; done; cp app/icon/icon.ico "$F/"
{ cat LICENSE; printf '\n\n'; cat THIRD-PARTY.txt; } > "$F/Licences.txt"; cp LICENSE "$F/LICENSE.txt"
# the lists of synths and effects for windows.iss
for env in plugins/*/bundle.env; do
  unset KIND; . "$env"
  cp "$built/$CRATE.dll" "$F/"; programs+=("$CRATE.dll")
  [[ ${KIND:-synth} == synth ]] && group=synths || group=effects
  echo "Name: $group\\$CRATE; Description: \"$NAME\"; Types: full" >> "$F/components-$group.iss"
  # {autocf} is Common Files for everyone, or the user's own Programs\Common
  cat >> "$F/files.iss" <<Y
Source: "$CRATE.dll"; DestDir: "{autocf}\\VST3\\$NAME.vst3\\Contents\\x86_64-win"; DestName: "$NAME.vst3"; Components: $group\\$CRATE; Flags: ignoreversion
Y
  # versions up to 0.3.0 also installed this
  echo "Type: files; Name: \"{autocf}\\CLAP\\$NAME.clap\"" >> "$F/old.iss"
done
cat "$F/components-synths.iss" <(echo 'Name: effects; Description: "Effects and vocoder"; Types: full') "$F/components-effects.iss" > "$F/components.iss"
cp scripts/release/windows.iss "$F/setup.iss"; cp scripts/release/windows-before.txt "$F/before.txt"

name="vintage-synths-$version-windows$trial"; sign=()
if [[ -z ${CERT:-} ]]; then name+=-unsigned
else
  [[ -z ${TEST:-} ]] || name+=-test-signed
  export MSYS2_ARG_CONV_EXCL='*'
  signtool=$(printf '%s\n' "/c/Program Files (x86)/Windows Kits/10/bin/"10.*/x64/signtool.exe | sort -V | tail -1)
  # with a time from Certum's clock, a signature outlives its certificate
  how=(sign /sha1 "$CERT" /fd sha256 /tr http://time.certum.pl /td sha256)
  for try in 1 2 3; do
    (cd "$F" && "$signtool" "${how[@]}" /d "Vintage Synths" "${programs[@]}") && break
    (( try < 3 )) || { echo "FAIL signing the plug-ins and the apps" >&2; exit 1; }
    sleep $((try * 15))
  done
  # Inno Setup's own words: $q is a quotation mark, $f the file
  sign=("/Scertificate=\$q$(cygpath -w "$signtool")\$q ${how[*]} /d \$qVintage Synths\$q \$f" /DSigned)
fi
args=("/DVersion=$version" "/F$name" "/O.." /Qp ${board[@]+"${board[@]}"} ${sign[@]+"${sign[@]}"} setup.iss)
if [[ -n $trial ]]; then
  export WINEPREFIX="$SYNTH_TOOLS/wineprefix" WINEDEBUG=-all WINEDLLOVERRIDES=winemenubuilder.exe=
  (cd "$F" && "$(echo "$SYNTH_TOOLS"/wine/*/Contents/Resources/wine/bin/wine)" 'C:\InnoSetup\ISCC.exe' "${args[@]}" 2>/dev/null)
else (cd "$F" && MSYS2_ARG_CONV_EXCL='*' "$SYNTH_TOOLS/InnoSetup/ISCC.exe" "${args[@]}"); fi
(cd "$OUT" && $([[ -n $trial ]] && echo shasum -a 256 || echo sha256sum) "$name.exe" > "$name.exe.sha256")
[[ -n ${CERT:-} ]] || echo "UNSIGNED: Windows will warn whoever opens it."
echo "made $OUT/$name.exe, $(( $(wc -c < "$OUT/$name.exe") / 1000000 )) MB"
