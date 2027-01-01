# Sourced by bundle.sh, app.sh, pedalboard.sh and release/mac.sh: makes Mac bundles from what cargo built. They still have to be signed.
#   named monor82                                          first: which plug-in
#   bundle component|vst3|clap LIBRARY FOLDER VERSION     makes FOLDER/<Name>.<format>
#   app_bundle PROGRAM APP VERSION [FOLDER [WHY]]         FOLDER has icon/icon.icns; WHY: for what it asks macOS for the microphone
bundle() {
  local B="$3/$NAME.$1" v=$4 maj min patch key
  IFS=. read -r maj min patch <<< "$v"
  rm -rf "${B:?}"; mkdir -p "$B/Contents/MacOS"
  cp "$2" "$B/Contents/MacOS/$NAME"
  scripts/own_names.py set "$B/Contents/MacOS/$NAME" "$CRATE $1 $v"
  if [[ $1 == component ]]; then
    sed -e "s/@NAME@/$NAME/g; s/@CRATE@/$CRATE/g; s/@SUBTYPE@/$SUBTYPE/g; s/@TYPE@/$TYPE/g; s/@WHAT@/$WHAT/g; s/@TAG@/$TAG/g; s/@VERSION@/$v/g" \
        -e "s/@AU_VERSION@/$(( maj << 16 | min << 8 | patch ))/g" scripts/Info.plist.in > "$B/Contents/Info.plist"
    # SECOND: the bundle holds a second Audio Unit, an ordinary effect for an audio track
    if [[ -n "${SECOND:-}" ]]; then
      p() { /usr/libexec/PlistBuddy -c "$1" "$B/Contents/Info.plist"; }
      p "Copy :AudioComponents:0 :AudioComponents:1"
      p "Set :AudioComponents:1:type aufx"; p "Set :AudioComponents:1:subtype $SECOND_SUBTYPE"
      p "Set :AudioComponents:1:name Dpvy: $NAME $SECOND"; p "Set :AudioComponents:1:description $NAME $SECOND ${WHAT/synthesizer/effect}"
      p "Set :AudioComponents:1:tags:0 Effects"
      p "Set :AudioComponents:1:factoryFunction GetPluginFactoryAUV2_1"
    fi
  else
    plutil -create xml1 "$B/Contents/Info.plist"
    for key in "CFBundleExecutable $NAME" "CFBundleName $NAME" "CFBundleIdentifier dev.dpvy.$CRATE.$1" "CFBundlePackageType BNDL" \
      "CFBundleSignature ????" "CFBundleShortVersionString $v" "CFBundleVersion $v" "CFBundleInfoDictionaryVersion 6.0"; do
      plutil -insert "${key%% *}" -string "${key#* }" "$B/Contents/Info.plist"
    done
  fi
  printf 'BNDL????' > "$B/Contents/PkgInfo"
  plutil -lint "$B/Contents/Info.plist" >/dev/null
}
# a bundle.env sets only what it needs, so what the last one set has to go
named() {
  unset KIND SECOND SECOND_SUBTYPE; source "plugins/$1/bundle.env"
  # a vocoder is an effect that hears the keys
  case "${KIND:-synth}" in
    effect) TYPE=aufx WHAT=effect TAG=Effects ;;
    vocoder) TYPE=aumf WHAT=vocoder TAG=Effects ;;
    *) TYPE=aumu WHAT=synthesizer TAG=Synthesizer ;;
  esac
}
version() { sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml; }
app_bundle() {
  local v=$3 name=${2:t:r}
  rm -rf "${2:?}"; mkdir -p "$2/Contents/MacOS" "$2/Contents/Resources"
  cp "$1" "$2/Contents/MacOS/$name"; cp "${4:-app}/icon/icon.icns" "$2/Contents/Resources/"
  cat > "$2/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>$name</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundleIdentifier</key><string>dev.dpvy.${(L)name// /-}</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleName</key><string>$name</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$v</string>
  <key>CFBundleVersion</key><string>$v</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.music</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
P
  [[ -z ${5:-} ]] || plutil -insert NSMicrophoneUsageDescription -string "$5" "$2/Contents/Info.plist"
  plutil -lint "$2/Contents/Info.plist" >/dev/null
}
