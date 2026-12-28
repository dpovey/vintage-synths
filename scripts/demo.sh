#!/bin/zsh
# Render every preset playing a phrase, after scripts/check.sh has built the bundles. Prints each one's level.
#   scripts/demo.sh Poly-78 Po78 1025 "30 37 3C 40 43" OUT.wav
# The number is the x of the panel's next-preset arrow; the notes (hex) are played one after another and held.
set -euo pipefail
cd "${0:A:h}/.."
name=$1; sub=$2; x=$3; notes=(${=4}); out=$5
a=()
n=$(grep -c 'Preset { name' plugins/${${name:l}//-/}/src/presets.rs)
for ((i = 1; i < n; i++)); do
  a+=(click $x 27); (( i == 1 )) && a+=(click $x 27)   # the first click only selects "Init"
  for k in $notes; do a+=(midi 90 $k 60 run .22); done
  a+=(run 1.4); for k in $notes; do a+=(midi 80 $k 0); done
  a+=(run 1.2)
done
target/auhost target/bundle/$name.component/Contents/MacOS/$name $sub open $a wav $out | grep -E 'run 1\.4|wrote'
