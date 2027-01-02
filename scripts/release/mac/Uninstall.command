#!/bin/zsh
# Removes what the Vintage Sims installer put on this Mac: the plug-ins, the app and this folder, whether they were installed for everyone
# or for you. It asks first. It goes by the installer's own list, Installed.txt, and for versions up to 0.3.0 by macOS's record of what was
# installed, so a plug-in you built or copied yourself elsewhere stays.
#   --yes doesn't ask; --mine leaves alone what was installed for everyone
# Your settings, and the sounds saved in your projects, stay too.
set -u
yes=0 mine=0; for a in "$@"; do case $a in --yes) yes=1 ;; --mine) mine=1 ;; *) echo "$a?"; exit 2 ;; esac; done
ID=dev.dpvy.vintage-synths
echo "This removes Vintage Sims: its plug-ins, its apps and this folder, Vintage Synths."
echo "Projects that use the synths will miss them until you install again. Close your music software first."
if (( ! yes )); then
  read "a?Remove them? [y/N] "
  [[ "$a" == [yY]* ]] || { echo "Nothing was removed."; exit 0; }
fi

# still ours, or what is left of ours after a failed try
ours() { [[ ! -e "$1/Contents/Info.plist" || "$(defaults read "$1/Contents/Info" CFBundleIdentifier 2>/dev/null)" == dev.dpvy.* ]]; }
# PLACE [sudo]: PLACE is where the installer's paths start, and has its own record of what was installed
clear_from() {
  local at=${1:?} as=${2:-} pkg base name f one n=0 stayed=0
  local here="${at%/}/Applications/Vintage Synths"
  # a line is App/, Components/ or VST3/ and the name of one bundle: nothing else is touched, whatever is in the list
  if [[ -f "$here/Installed.txt" ]]; then
    [[ -r "$here/Installed.txt" ]] || { echo "Could not read $here/Installed.txt, so nothing was removed from ${at%/}/."; failed=1; return; }
    while IFS= read -r one; do
      [[ $one =~ '^(App/[^/]+\.app|Components/[^/]+\.component|VST3/[^/]+\.vst3)$' ]] || continue
      [[ $one == App/* ]] && f="$here/${one#App/}" || f="${at%/}/Library/Audio/Plug-Ins/$one"
      if [[ -e "$f" ]] && ours "$f"; then
        $=as rm -rf "${f:?}"
        [[ -e "$f" ]] && { echo "Could not remove $f"; (( ++stayed )); } || (( ++n ))
      fi
    done < "$here/Installed.txt"
  fi
  for pkg in $(pkgutil --volume "$at" --pkgs 2>/dev/null | grep "^$ID\."); do
    base=$(pkgutil --volume "$at" --pkg-info $pkg | sed -n 's/^location: //p')
    # what it installed is one bundle; the common part, which has none, is dealt with below
    name=$(pkgutil --volume "$at" --only-dirs --files $pkg | grep -E -m 1 '^[^/]+\.(component|vst3|clap|app)$')
    f="${at%/}/${base#/}/$name"
    if [[ -n $name && -e "$f" ]] && ours "$f"; then
      $=as rm -rf "${f:?}"
      # the record stays with it, so that this can be tried again
      if [[ -e "$f" ]]; then echo "Could not remove $f"; (( ++stayed )); continue; fi
      (( ++n ))
    fi
    [[ $pkg == $ID.common ]] || $=as pkgutil --volume "$at" --forget $pkg >/dev/null
  done
  f=$here
  if (( stayed )); then
    failed=1
  else
    if [[ -f "$f/Uninstall.command" ]]; then
      $=as rm -f "$f/Uninstall.command" "$f/Licences.txt" "$f/Installed.txt" "$f/.DS_Store"; $=as rmdir "$f" 2>/dev/null || echo "Something else is in $f, so that folder stays."
    fi
    $=as pkgutil --volume "$at" --forget $ID.common >/dev/null 2>&1
  fi
  echo "Removed $n plug-ins and apps from ${at%/}/Library/Audio/Plug-Ins and ${at%/}/Applications."
}
has() { [[ -f "${1%/}/Applications/Vintage Synths/Installed.txt" ]] || pkgutil --volume "$1" --pkgs 2>/dev/null | grep -q "^$ID\."; }
found=0 failed=0
if has "$HOME"; then found=1; clear_from "$HOME"; fi
if (( ! mine )) && has /; then found=1; echo "The copies for everyone need an administrator's password."; clear_from / sudo; fi
(( found )) || echo "The installer has no record of Vintage Sims on this Mac, so nothing was removed."
if (( failed )); then
  echo "Some of it is still there. If macOS stopped this, allow Terminal in System Settings > Privacy & Security > App Management, then run this again."
  exit 1
fi
echo "Done. You can close this window."
