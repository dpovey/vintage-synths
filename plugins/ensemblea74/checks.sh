# What scripts/check.sh tries with this plug-in, with its functions
use Ensemble-A74 aufx:En74
SUB=aufx:En74; host tone 440 .3 run .5 run 1
for SUB in aufx:En74 aufx1:En74; do
  got=$(host tone 440 .3 run .5 set Modulation=0 run .5 run .5 | grep '^run' | tail -1); [[ $got == *'changed 0.0000000' ]] && echo "ok   $SUB off" || { echo "FAIL $got"; exit 1; }
  got=$(host tone 440 .3 run .5 run 1 | grep '^run' | tail -1); [[ $got == *'L-R 0.'*[1-9]*' cpu'* ]] && echo "ok   $SUB wide" || { echo "FAIL $got"; exit 1; }
done
SUB=aufx:En74
expect 'Modulation = 0.0000' open click 101 148 get Modulation
host open tone 440 .3 shot target/check/ensemblea74.png
