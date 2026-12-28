#!/bin/zsh
# Removes what the Vintage Synths installer put on this Mac: the plug-ins, the app and this folder, whether they were installed for everyone
# or for you. It asks first. It goes by the installer's own record, so a plug-in you built or copied yourself elsewhere stays.
# Your settings, and the sounds saved in your projects, stay too.
set -u
ID=dev.dpvy.vintage-synths
echo "This removes Vintage Synths: its plug-ins, its app and this folder."
echo "Projects that use the synths will miss them until you install again. Close your music software first."
if [[ "${1:-}" != --yes ]]; then
  read "a?Remove them? [y/N] "
  [[ "$a" == [yY]* ]] || { echo "Nothing was removed."; exit 0; }
fi

# PLACE [sudo]: PLACE is where the installer's paths start, and has its own record of what was installed
clear_from() {
  local at=${1:?} as=${2:-} pkg base name f n=0
  for pkg in $(pkgutil --volume "$at" --pkgs | grep "^$ID\."); do
    base=$(pkgutil --volume "$at" --pkg-info $pkg | sed -n 's/^location: //p')
    # what it installed is one bundle; the common part, which has none, is dealt with below
    name=$(pkgutil --volume "$at" --only-dirs --files $pkg | grep -E -m 1 '^[^/]+\.(component|vst3|clap|app)$')
    f="${at%/}/${base#/}/$name"
    # only if it is still ours
    if [[ -n $name && "$(defaults read "$f/Contents/Info" CFBundleIdentifier 2>/dev/null)" == dev.dpvy.* ]]; then
      $=as rm -rf "${f:?}" && (( ++n ))
    fi
    $=as pkgutil --volume "$at" --forget $pkg >/dev/null
  done
  f="${at%/}/Applications/Vintage Synths"
  if [[ -f "$f/Uninstall.command" ]]; then
    $=as rm -f "$f/Uninstall.command" "$f/Licences.txt"; $=as rmdir "$f" 2>/dev/null || echo "Something else is in $f, so that folder stays."
  fi
  echo "Removed $n plug-ins and apps from ${at%/}/Library/Audio/Plug-Ins and ${at%/}/Applications."
}
has() { pkgutil --volume "$1" --pkgs 2>/dev/null | grep -q "^$ID\."; }
found=0
if has "$HOME"; then found=1; clear_from "$HOME"; fi
if has /; then found=1; echo "The copies for everyone need an administrator's password."; clear_from / sudo; fi
(( found )) || echo "The installer has no record of Vintage Synths on this Mac, so nothing was removed."
echo "Done. You can close this window."
