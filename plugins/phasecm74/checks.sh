# What scripts/check.sh tries with this plug-in, with its functions
use Phase-Cm74 aufx:Ph74
# direct is the sound unchanged, also after it was mixed; both and delayed change it, and it ends after its input
for SUB in aufx:Ph74 aufx1:Ph74 aufx11:Ph74; do
  through '*changed 0.0000000' tone 440 .3 run .5 set Output=0 run .5 run .5
  through '*changed 0.[1-9]*' tone 440 .3 run .5 run 1
  through '*peak 0.0000 *' set Fault=1 tone 440 .3 run .5 tone 0 0 run 1.5 run .5
done
SUB=aufx:Ph74
host tone 440 .3 run .1 info | grep -qx 'tail 1.900 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Output=2 set Fault=0.3 set 'Delay Bias=0.2' tone 440 .3 run .1 state
expect 'Output = 0.0000' open click 190 258 get Output
expect 'Output = 2.0000' open click 285 258 get Output
expect 'Delay Bias = 0.6*' open drag 515 142 -40 get 'Delay Bias'
expect 'Control Sensitivity = 0.1*' open drag 285 70 36 get 'Control Sensitivity'
expect 'Fault = 0.5*' open drag 371 252 -90 get Fault
expect 'Fault = 0.0000' open drag 371 252 -90 twice 371 252 get Fault
host open tone 440 .3 shot target/check/phasecm74.png
