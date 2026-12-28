#!/bin/zsh
# Render the effects' demos into demo/, offline, after scripts/check.sh has built the bundles. The notes and patches are our own.
set -euo pipefail
cd "${0:A:h}/.."
W=target/check/demos; mkdir -p $W
host() { local n=$1 s=$2; shift 2; target/auhost "target/bundle/$n.component/Contents/MacOS/$n" $s "$@" | { grep '^run' || true; }; }

# Phase-74: one noise explosion from Duo-78, dry; through the unit; and through one with a fault
boom='{"cmd":"patch","name":"Explosion","values":{"level1":0,"level2":0,"noise":1,"noise_type":0,"cutoff":0.93,"resonance":0.12,"vcf_env":0,
  "vcf_key":0,"attack":0.005,"decay":4.5,"sustain":0,"release":4.5,"vca_env_from":1,"volume":0.8}}'
host Duo-78 Du78 ctl "${boom//$'\n'/}" run .1 midi 90 24 7F run 5 midi 80 24 0 run .5 wav $W/explosion.wav
host Phase-74 aufx:Ph74 set Output=0 feed $W/explosion.wav run 5.4 \
  set Output=1 set 'Delay Bias=0.12' set 'Control Sensitivity=0.75' feed $W/explosion.wav run 5.4 \
  set Fault=0.7 feed $W/explosion.wav run 5.4 wav demo/phase74-explosion.wav
