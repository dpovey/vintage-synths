# What scripts/check.sh tries with this plug-in, with its functions
use Mono-R82 Mo82
# A2 C#3 E3 are 110, 138.6 and 164.8 Hz
A='1[01][09]-1[01][09] ' C='13[89]-13[89] ' E='16[45]-16[45] '
chord=(midi 90 2D 64 midi 90 31 64 midi 90 34 64)
steps $A$C$E$C$A 5   set Arpeggio=2 set 'Arpeggio Clock=4' $chord
steps $A$C$E$A 4     set Arpeggio=1 set 'Arpeggio Clock=4' play 7 $chord
# hold: the keys come up and it goes on; a slower song slows it
steps $A$E$C$A 4     set Arpeggio=3 set Hold=1 set 'Arpeggio Clock=4' play 0 $chord midi 80 2D 0 midi 80 31 0 midi 80 34 0
steps $A$A$C$C$E 5   set Arpeggio=1 set 'Arpeggio Clock=4' tempo 70.3125 play 0 $chord
steps $A$A$C$C$E 5   set Arpeggio=1 set 'Arpeggio Clock=2' $chord
