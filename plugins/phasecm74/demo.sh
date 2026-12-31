# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Phase-Cm74: one noise explosion from Duo-A78, dry; through the unit, set as in the BBC's film (a delay of 1.5 ms, sensitivity at MAX); and with the fault
boom='{"cmd":"patch","name":"Explosion","values":{"level1":0,"level2":0,"noise":1,"noise_type":0,"cutoff":0.93,"resonance":0.12,"vcf_env":0,
  "vcf_key":0,"attack":0.005,"decay":4.5,"sustain":0,"release":4.5,"vca_env_from":1,"volume":0.8}}'
host Duo-A78 Du78 ctl "${boom//$'\n'/}" run .1 midi 90 24 7F run 5 midi 80 24 0 run .5 wav $W/explosion.wav
host Phase-Cm74 aufx:Ph74 set Output=0 feed $W/explosion.wav run 5.4 \
  set Output=1 set 'Delay Bias=0.535' set 'Control Sensitivity=1' feed $W/explosion.wav run 5.4 \
  set Fault=1 feed $W/explosion.wav run 5.4 wav $W/phase.wav
keep $W/phase.wav phasecm74-explosion
