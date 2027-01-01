# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""The CR-78's voices in ngspice, from netlists that two readers of its service notes typed each on their own, before the plug-in was written. notes/drum-r78.md has the sources and what was left open.

  uv run scripts/drumr78_circuits.py [voice ...]       the drawing in ngspice beside the plug-in's own code, at the amplifier's output; without a name: all
  uv run scripts/drumr78_circuits.py sheet [voice ...] the plug-in's sounds measured as page 15 of the service notes does
  uv run scripts/drumr78_circuits.py real [voice ...]  how much the drawing's transistors owe to the Early effect and their capacitances
  uv run scripts/drumr78_circuits.py numbers           ngspice's volts for the tests, into plugins/drumr78/src/kit/ngspice.txt

Noise is a tone here, of 7 kHz behind what its trimmer has behind it, for two noises can't be compared.
"""
BLOCKS = {
"bd": """C584BD pin3 d505_k 27n
R631 d505_k 0 270k
D505 d505_a d505_k d1s1588
R632 d505_a r634_b 150k
R633 r634_b 0 56k
R634 c585_l r634_b 15k
C585 q504_c c585_l 82n
C586 c585_l c586_r 82n
RVR57 c586_r vr57_b 5k
R635 vr57_b 0 10k
C587 c586_r c587_r 68n
R636 c587_r 0 15k
C588 c587_r q504_b 68n
R638 q504_c q504_b 1.5meg
R639 v15b q504_c 10k
Q504 q504_c q504_b q504_e q2sc900
RVR58 q504_e vr58_b 250
R637 vr58_b 0 100
C589 q504_c c589_r 27n
R640 c589_r 0 10k
R641 c589_r pin36 18k""",
"hb": """C567 pin6 d502_k 27n
R601 d502_k 0 270k
D502 d502_a d502_k d1s1588
R602 d502_a r604_b 390k
R603 r604_b 0 56k
R604 c568_l r604_b 15k
C568 q501_c c568_l 8.2n
C569 c568_l c569_r 8.2n
RVR51 c569_r vr51_b 5k
R605 vr51_b 0 10k
C570 c569_r c570_r 6.8n
R606 c570_r 0 15k
C571 c570_r q501_b 6.8n
R608 q501_c q501_b 1.5meg
R609 v15b q501_c 10k
Q501 q501_c q501_b q501_e q2sc900
RVR52 q501_e vr52_b 250
R607 vr52_b 0 100
C572 q501_c c572_r 2.2n
R610 c572_r bus 1.5meg""",
"lb": """C573 pin4 d503_k 27n
R611 d503_k 0 270k
D503 d503_a d503_k d1s1588
R612 d503_a r614_b 390k
R613 r614_b 0 56k
R614 c574_l r614_b 15k
C574 q502_c c574_l 18n
C575 c574_l c575_r 12n
RVR53 c575_r vr53_b 5k
R615 vr53_b 0 10k
C576 c575_r c576_r 12n
R616 c576_r 0 15k
C577 c576_r q502_b 10n
R618 q502_c q502_b 1.5meg
R619 v15b q502_c 10k
Q502 q502_c q502_b q502_e q2sc900
RVR54 q502_e vr54_b 250
R617 vr54_b 0 100
C578 q502_c c578_r 8.2n
R620 c578_r bus 680k""",
"lc": """C579 pin5 d504_k 27n
R621 d504_k 0 270k
D504 d504_a d504_k d1s1588
R622 d504_a r624_b 390k
R623 r624_b 0 56k
R624 c580_l r624_b 15k
C580 q503_c c580_l 27n
C581 c580_l c581_r 22n
RVR55 c581_r vr55_b 5k
R625 vr55_b 0 10k
C582 c581_r c582_r 22n
R626 c582_r 0 15k
C583 c582_r q503_b 22n
R628 q503_c q503_b 1.5meg
R629 v15b q503_c 10k
Q503 q503_c q503_b q503_e q2sc900
RVR56 q503_e vr56_b 250
R627 vr56_b 0 100
C584LC q503_c c584_r 10n
R630 c584_r bus 560k""",
"claves": """C500 pin2 d500_k 27n
R500 d500_k 0 270k
D500 d500_a d500_k d1s1588
R501 d500_a 0 2.2meg
R502 d500_a c501_t 47k
C501 c501_t 0 4.7n
C502 c501_t l1_t 2.2n
L1 l1_t l1_w 0.7
RL1 l1_w 0 140
C506 l1_t 0 4.7n
C503 l1_t c503_r 250p
C505 c503_r 0 5.6n
C504 c503_r bus 1n""",
"rs": """C590 pin1 d501_k 27n
R503 d501_k 0 270k
D501 d501_a d501_k d1s1588
R504 d501_a l2_t 47k
R505 l2_t 0 47k
L2 l2_t l2_w 0.7
RL2 l2_w 0 140
C591 l2_t 0 15n
C592 l2_t 0 1.5n
C593 l2_t bus 470p""",
"sd": """C508 pin7 d506_k 27n
R506 d506_k 0 270k
D506 d506_a d506_k d1s1588
R507 d506_a r516_b 220k
R517 r516_b 0 68k
R516 c509_l r516_b 15k
C509 q505_c c509_l 10n
C510 c509_l c510_r 10n
R518 c510_r 0 15k
C511 c510_r q505_b 5.6n
C512 q505_c q505_b 100p
R519 q505_c q505_b 1meg
R520 v15 q505_c 4.7k
Q505 q505_c q505_b 0 q2sc900
C513 q505_c c513_r 22n
R522 c513_r bus 1.5meg
D507 d507_a d506_k d1s1588
R508 d507_a q514_b 470k
R523 v15 q514_b 820k
R524 v15 q514_c 10k
Q514 q514_c q514_b 0 q2sc1815
D508 q514_c c514_t d1s1588
C514 c514_t 0 18n
R511 c514_t c515_t 1.5meg
C515 c515_t vr61_w 8.2n
R512 c515_t q506_b 47k
R513 q506_b 0 470k
Q506 q506_c q506_b 0 q2sc900
R514 v15 q506_c 2.7k
C516 v15 q506_c 5.6n
C517 q506_c c517_r 250p
R515 c517_r bus 100k""",
"hh": """C524 pin9 d513_k 27n
D513 pin13 d513_k d1s1588
R533 d513_k 0 270k
D514 d514_a d513_k d1s1588
R534 d514_a q516_b 330k
R535 v15 q516_b 820k
R536 v15 q516_c 10k
Q516 q516_c q516_b 0 q2sc1815
D515 q516_c c525_t d1s1588
C525 c525_t 0 18n
R537 c525_t gate 1.5meg
R531 gate q507_b 33k
R532 q507_b 0 330k
Q507 q507_c q507_b 0 q2sc900
L3 v15 l3_w 45m
RL3 l3_w q507_c 170
C521 v15 q507_c 6.8n
C522 q507_c pin37 470p
C523 pin37 bus 470p
C528 gate vr60_w 8.2n""",
"cy": """C518 pin8 d509_k 27n
D509 pin13 d509_k d1s1588
R525 d509_k 0 270k
D510 d510_a d509_k d1s1588
R526 d510_a q515_b 270k
R527 v15 q515_b 820k
R528 v15 q515_c 8.2k
Q515 q515_c q515_b 0 q2sc1815
D511 q515_c c519_t d1s1588
C519 c519_t 0 8.2n
R529 c519_t gate 470k
D512 q515_c c520_t d1s1588
C520 c520_t 0 120n
R530 c520_t gate 4.7meg
R531 gate q507_b 33k
R532 q507_b 0 330k
Q507 q507_c q507_b 0 q2sc900
L3 v15 l3_w 45m
RL3 l3_w q507_c 170
C521 v15 q507_c 6.8n
C522 q507_c pin37 470p
C523 pin37 bus 470p
C528 gate vr60_w 8.2n""",
"m": """C526 pin10 d516_k 27n
D516 pin14 d516_k d1s1588
R538 d516_k 0 270k
D517 d517_a d516_k d1s1588
R539 d517_a q517_b 560k
R540 v15 q517_b 820k
R541 v15 q517_c 10k
Q517 q517_c q517_b 0 q2sc1815
D518 q517_c c527_t d1s1588
C527 c527_t 0 8.2n
R542 c527_t gate 1meg
R531 gate q507_b 33k
R532 q507_b 0 330k
Q507 q507_c q507_b 0 q2sc900
L3 v15 l3_w 45m
RL3 l3_w q507_c 170
C521 v15 q507_c 6.8n
C522 q507_c pin37 470p
C523 pin37 bus 470p
C528 gate vr60_w 8.2n""",
"tb": """R551 pin20 q522_b 56k
Q522 q522_c q522_b 0 q2sc1815
R553 v15 q522_c 10k
C534 q522_c d529_k 27n
R556 d529_k 0 270k
D529 pin21 d529_k d1s1588
D521 d521_a d529_k d1s1588
R557 d521_a q524_b 270k
R552 pin19 q523_b 56k
Q523 q523_c q523_b 0 q2sc1815
R554 v15 q523_c 10k
C535 q523_c d528_k 27n
R555 d528_k 0 270k
D528 pin21 d528_k d1s1588
D522 d522_a d528_k d1s1588
R558 d522_a q524_b 820k
R681 v15 q524_b 820k
Q524 q524_c q524_b 0 q2sc1815
R559 v15 q524_c 10k
D523 q524_c c536_t d1s1588
C536 c536_t 0 56n
R560 c536_t c537_t 2.2meg
C537 c537_t vr62_w 10n
R561 c537_t q509_b 47k
R562 q509_b 0 470k
Q509 q509_c q509_b 0 q2sc900
L5 v15 l5_w 45m
RL5 l5_w q509_c 170
C538 v15 q509_c 33n
C539 q509_c pin30 250p
RVR21a pin30 r702_l 1
RVR21b r702_l 0 10k
R702 r702_l bus 33k""",
"gu": """R667 pin17 q518_b 56k
Q518 q518_c q518_b 0 q2sc1815
R669 v15 q518_c 10k
R671 q518_c d519_k 82k
R677 d519_k 0 18k
D519 q520_b d519_k d1s1588
R668GU pin18 q519_b 56k
Q519 q519_c q519_b 0 q2sc1815
R670 v15 q519_c 10k
D527 q519_c d527_k d1s1588
R672 d527_k r543_b 47k
R543 q520_b r543_b 82k
R544 q521_b r543_b 56k
R545 r543_b vr59_l 56k
RVR59 vr59_l v15 50k
R676 v15 r676_l 3.9k
R673 r676_l q520_c 5.6k
R674 r676_l d520_a 15k
R675 r676_l q521_c 10k
Q520 q520_c q520_b q508_e q2sc1815
Q521 q521_c q521_b q508_e q2sc1815
C529 q520_c q521_b 68n
C530 d520_a q520_b 68n
D520 d520_a q521_c d1s1588
R546 q521_c c531_t 2.2meg
C531 c531_t vr63_w 22n
R547 c531_t q508_b 47k
R548 q508_b q508_e 470k
Q508 q508_c q508_b q508_e q2sc900
L4 v15 l4_w 45m
RL4 l4_w q508_c 170
C532 v15 q508_c 15n
C507 q508_e 0 100u
R549 v15 q508_e 10k
R550 q508_e 0 820
C533 q508_c pin29 250p
RVR20a pin29 r701_l 1
RVR20b r701_l 0 10k
R701 r701_l bus 33k""",
"mb": """R566 pin22 q526_b 470k
R567 v15 q526_b 820k
R568 v15 q526_c 10k
Q526 q526_c q526_b 0 q2sc1815
D524 q526_c c540_t d1s1588
C540 c540_t 0 22n
R569 c540_t c541_t 4.7meg
C541 c541_t mb_sum 15n
R570 c541_t q510_b 100k
R571 q510_b 0 270k
Q510 q510_c q510_b 0 q2sc900
L6 v15 l6_w 45m
RL6 l6_w q510_c 170
R668MB v15 q510_c 10k
C542 v15 q510_c 18n
C543 q510_c pin31 100p
RVR22a pin31 r703_l 1
RVR22b r703_l 0 10k
R703 r703_l bus 33k
R581 mb_sum 0 10k
RVR64 r573_l r572_l 10k
R572 r572_l ic501_6 39k
R573 r573_l ic501_5 4.7k
C544 r573_l ic501_8 1.5n
R578 ic501_8 mb_sum 470k
BIC501_6 ic501_6x 0 V=2.5*(1-tanh(20*(v(ic501_5)-2.5)))
RIC501_6 ic501_6x ic501_6 500
DIC501_5h ic501_5 v5 d1s1588
DIC501_5l 0 ic501_5 d1s1588
BIC501_8 ic501_8x 0 V=2.5*(1-tanh(20*(v(ic501_6)-2.5)))
RIC501_8 ic501_8x ic501_8 500
RVR65 r575_l r574_l 10k
R574 r574_l ic501_2 39k
R575 r575_l ic501_1 4.7k
C545 r575_l ic501_4 1.8n
R579 ic501_4 mb_sum 470k
BIC501_2 ic501_2x 0 V=2.5*(1-tanh(20*(v(ic501_1)-2.5)))
RIC501_2 ic501_2x ic501_2 500
DIC501_1h ic501_1 v5 d1s1588
DIC501_1l 0 ic501_1 d1s1588
BIC501_4 ic501_4x 0 V=2.5*(1-tanh(20*(v(ic501_2)-2.5)))
RIC501_4 ic501_4x ic501_4 500
RVR66 r577_l r576_l 10k
R576 r576_l ic501_12 39k
R577 r577_l ic501_13 4.7k
C546 r577_l ic501_10 2.2n
R580 ic501_10 mb_sum 470k
BIC501_12 ic501_12x 0 V=2.5*(1-tanh(20*(v(ic501_13)-2.5)))
RIC501_12 ic501_12x ic501_12 500
DIC501_13h ic501_13 v5 d1s1588
DIC501_13l 0 ic501_13 d1s1588
BIC501_10 ic501_10x 0 V=2.5*(1-tanh(20*(v(ic501_12)-2.5)))
RIC501_10 ic501_10x ic501_10 500""",
"cb": """R582 pin16 q527_b 56k
Q527 q527_c q527_b 0 q2sc1815
R583 v15 q527_c 10k
C547 q527_c d525_k 27n
R584 d525_k 0 270k
D525 d525_a d525_k d1s1588
R585 d525_a q528_b 560k
R586 v15 q528_b 820k
R587 v15 q528_c 10k
Q528 q528_c q528_b 0 q2sc1815
D526 q528_c c548_t d1s1588
C548 c548_t 0 22n
R588 c548_t c549_t 1.5meg
C549 c549_t cb_sum 18n
R589 c549_t q511_b 100k
R590 q511_b 0 270k
Q511 q511_c q511_b 0 q2sc900
L7 v15 l7_w 45m
RL7 l7_w q511_c 170
R592 v15 q511_c 1k
C550 v15 q511_c 0.47u
C551 q511_c c551_b 1n
R591 c551_b bus 270k
C552 q529_c c552_l 8.2n
C553 c552_l c553_r 8.2n
C554 c553_r q529_b 8.2n
RVR67 c552_l vr67_b 2.5k
R593 vr67_b 0 2.2k
R594 c553_r 0 4.7k
R595 q529_c q529_b 1.5meg
R596 v5 q529_c 8.2k
Q529 q529_c q529_b 0 q2sc1815
R678 q529_c cb_sum 150k
C555 q530_c c555_l 18n
C556 c555_l c556_r 10n
C557 c556_r q530_b 10n
RVR68 c555_l vr68_b 2.5k
R597 vr68_b 0 2.2k
R598 c556_r 0 4.7k
R599 q530_c q530_b 1.5meg
R600 v5 q530_c 8.2k
Q530 q530_c q530_b 0 q2sc1815
R680 q530_c cb_sum 100k
R679 cb_sum 0 2.7k""",
"mix": """R642 bus pin36 27k
RVR70a pin36 0 25k
RVR70b pin37 0 25k""",
"amp": """R643 bus r643_r 1k
C603 q512_b r643_r 0.47u
R644 q512_c q512_b 560k
C565 q512_c q512_b 47p
R645 q512_b 0 100k
R659 q512_e 0 100
Q512 q512_c q512_b q512_e q2sc900
R647 c558_t q512_c 22k
C558 c558_t 0 47u
R646 v15b c558_t 10k
C559 c559_r q512_c 1u
R649 c559_r ic502_3 56k
R650 ic502_3 half 1k
R651 ic502_2 half 1k
R648 v15b half 10k
R652 half 0 10k
C560 half 0 47u
R509 ic502_2 vr69_w 1meg
RVR69a v15b vr69_w 25k
RVR69b vr69_w 0 25k
BIC502o half ic502_6 I=i(VIC502)*tanh((v(ic502_3)-v(ic502_2))/0.0517)
VIC502 ic502_1 ic502_1d 0
DIC502 ic502_1d 0 d1s1588
R654 ic502_6 half 47k
BIC502b ic502_8 0 V=v(ic502_6)
C561 ic502_8 c561_r 4.7u
R655 c561_r q513_b 220k
R656 q513_c q513_b 820k
Q513 q513_c q513_b q513_e q2sc900
R657 v15b q513_c 3.3k
R658 q513_e 0 220
C562 q513_c pin34 4.7u""",
"out": """RVR23a pin34 out2 1
RVR23b out2 0 10k
R750 out2 jack_low 10k
R752 out2 r752_b 10k
R753 r752_b 0 22k
R751 r752_b jack_high 220k
C700 r752_b jack_high 250p""",
"fade": """R660 pin32 q534_b 100k
Q534 q534_c q534_b q534_e q2sa1015
R662 q534_e 0 150k
R661 v15b q534_e 39k
R653 q534_c ic502_1 10k
Q532 ic502_1 q532_b 0 q2sc1815
R665 q535_c q532_b 1k
Q535 q535_c v15b q535_e q2sa1015
C564 q535_e 0 4.7u
R666 v15b q535_e 100k""",
"accent": """R163 ic_acc q16_b 56k
Q16 acc q16_b 0 q2sc1815
R179 v15 acc 10k
R120 fade_in q5_b 56k
Q5 q5_c q5_b 0 q2sc1815
R121 v15 q5_c 10k
R122 q5_c q6_b 1k
Q6 v15 q6_b q6_e q2sc1815
R123 q6_e d107_a 560
R124 d107_a 0 560
D107 d107_a c118_t d1s1588
R260 q6_e d350_a 100
D350 d350_a d350_k d1s1588
R261 d350_k r261_r 27k
R262 r261_r c118_t 27k
RS34 d350_k c118_t 1
D351 d351_a q6_e d1s1588
R263 d351_a r263_r 82k
R264 r263_r c118_t 120k
RS35 d351_a c118_t 1
C118 c118_t 0 33u
R200 c118_t q7_b 1k
Q7 v15 q7_b q7_e q2sc1815
R125 q7_e 0 10k
R199 acc q8_b 56k
Q8 q8_c q8_b 0 q2sc1815
R126 q7_e q8_c 10k
C119 q8_c d108_a 180n
R127 d108_a 0 100k
D108 d108_a c126_t d1s1588
C126 c126_t 0 33n
R128 c126_t q9_b 1k
Q9 v15 q9_b q9_e q2sc1815
R233 q9_e vr104_t 470
RVR104a vr104_t vr104_w 1
RVR104b vr104_w 0 10k
R129 vr104_w q10_b 1k
Q10 v15 q10_b q10_e q2sc1815
R198 q10_e 0 10k
R133 q10_e ic117_2 120k
R132 q7_e ic117_2 470k
R135 vr103_w ic117_2 470k
RVR103a v15 vr103_w 25k
RVR103b vr103_w vr103_b 25k
R234 vr103_b 0 10k
R136 ic117_3 0 10k
R137 v15 ic117_3 10k
R134 ic117_2 fc 68k
BIC117B fc 0 V=min(13.7,max(0.1,1e4*(v(ic117_3)-v(ic117_2))))""",
}

import re, sys
import numpy as np
import spice

RATE, T0, LENGTH = 192_000, .02, .02   # ours, samples a second; when the trigger comes in ngspice; how long it lasts
# No gain or capacitance is printed: `REAL` has those of such transistors as the readers assumed them, and `PLAIN` only the gains. Ours has the Early effect as a resistor, and one capacitance
PLAIN = """.model q2sc900 npn(IS=1e-14 BF=400 BR=1)
.model q2sc1815 npn(IS=1e-14 BF=300 BR=1)
.model q2sa1015 pnp(IS=1e-14 BF=180 BR=1)
.model q2sc828 npn(IS=1e-14 BF=250)
.model d1s1588 d(IS=2.5n N=1.75)
"""
REAL = """.model q2sc900 npn(IS=1e-14 BF=400 VAF=100 CJE=8p CJC=3p TF=0.5n)
.model q2sc1815 npn(IS=1e-14 BF=300 VAF=100 CJE=10p CJC=3p TF=0.5n)
.model q2sa1015 pnp(IS=1e-14 BF=180 VAF=100 CJE=10p CJC=4p TF=0.5n)
.model q2sc828 npn(IS=1e-14 BF=250 VAF=100)
.model d1s1588 d(IS=2.5n N=1.75 RS=0.6 CJO=3p TT=4n)
"""
# name in the plug-in's order of drums, block, its trigger's wires, trimmers as the plug-in has them, and where noise or tones come in: a node and the ohms behind it
RUST = "Bass Snare Rim Hat Cymbal Maracas Claves Bell HighBongo LowBongo Conga Tambourine Guiro Metal".split()
VOICES = {
    "bass": ("Bass", "bd", ["pin3"], {"RVR57": 6406, "RVR58": 304}, None), "high": ("HighBongo", "hb", ["pin6"], {"RVR51": 5469, "RVR52": 242}, None),
    "low": ("LowBongo", "lb", ["pin4"], {"RVR53": 470, "RVR54": 242}, None), "conga": ("Conga", "lc", ["pin5"], {"RVR55": 1719, "RVR56": 205.5}, None),
    "claves": ("Claves", "claves", ["pin2"], {}, None), "rim": ("Rim", "rs", ["pin1"], {}, None), "snare": ("Snare", "sd", ["pin7"], {}, "vr61_w"),
    "hat": ("Hat", "hh", ["pin9"], {}, "vr60_w"), "cymbal": ("Cymbal", "cy", ["pin8"], {}, "vr60_w"), "maracas": ("Maracas", "m", ["pin10"], {}, "vr60_w"),
    "tambourine": ("Tambourine", "tb", ["pin20"], {}, "vr62_w"), "soft": ("Tambourine", "tb", ["pin19"], {}, "vr62_w"),
    "scrape": ("Guiro", "gu", ["pin17"], {"RVR59": 40e3}, "vr63_w"), "scratch": ("Guiro", "gu", ["pin17", "pin18"], {"RVR59": 40e3}, "vr63_w"),
    "metal": ("Metal", "mb", ["pin9"], {}, "mb_sum"), "bell": ("Bell", "cb", ["pin16"], {}, "cb_sum"),
}
# where the plug-in has the noise's four trimmers of 50 k, and what each has behind its wiper, as have the sums of squares and of bells
SET = {name: float(at) for name, at in re.findall(r"const (\w+): Trimmer = Trimmer\(([\d.]+)\)", (spice.ROOT / "plugins/drumr78/src/kit/noise.rs").read_text())}
def wiper(name): return 50e3 * SET[name] * (1 - SET[name]) + 400
BEHIND = {"vr60_w": wiper("HATS"), "vr61_w": wiper("SNARE"), "vr62_w": wiper("JINGLES"), "vr63_w": wiper("SCRAPE"), "mb_sum": 1 / (3 / 470e3 + 1e-4), "cb_sum": 1 / (1 / 150e3 + 1 / 100e3 + 1 / 2.7e3)}
TONE = {"vr60_w": (.02, 7e3), "vr61_w": (.02, 7e3), "vr62_w": (.02, 4e3), "vr63_w": (.02, 6e3), "mb_sum": (.05, 5e3), "cb_sum": (.05, 700.)}

def only(block, names):
    """The lines of these parts."""
    return "\n".join(l for l in BLOCKS[block].splitlines() if l.split()[0] in names)
def without(block, pattern):
    return "\n".join(l for l in BLOCKS[block].splitlines() if not re.fullmatch(pattern, l.split()[0]))
# hi-hat's and cymbal's pulses also lead to the metallic beat's gate, and that one's pulse from either
TO_METAL = only("mb", ["R566", "R567", "R568", "Q526"]) + "\nRlink pin13 pin22 1\n"
PULSE = only("hh", ["C524", "D513", "R533", "D514", "R534", "R535", "R536", "Q516"])
# the sliders of voices that are silent, in the middle
SLIDERS = {"tb": "Rsa pin30 0 1g\nRsb r702_l 0 5k\nRsc r702_l bus 33k\n", "gu": "Rsd pin29 0 1g\nRse r701_l 0 5k\nRsf r701_l bus 33k\n", "mb": "Rsg pin31 0 1g\nRsh r703_l 0 5k\nRsi r703_l bus 33k\n"}

def net(voice, accent=False, models=REAL, plain=False, length=LENGTH, over={}):
    """One stroke, alone, with everything that hangs on the bus. `accent`: with the accent's trigger too. `plain`: without any sound coming in."""
    _, block, pins, trimmers, where = VOICES[voice]
    text = BLOCKS[block]
    if block == "cb": text = without("cb", r"C55[2-7]|RVR6[78]|R59[3-9]|R600|Q529|Q530|R678|R679|R680")
    if block == "mb": text = without("mb", r"R57[2-9]|R58[01]|RVR6[456]|C54[456]|[BRD]IC501_\w+") + "\nRlink pin13 pin22 1\n" + PULSE
    if block in ("hh", "cy"): text += "\n" + TO_METAL
    if block == "m": text += "\nRopen pin14 0 1g"
    if block == "tb": text += "\nRopen pin21 0 1g"
    lines = []
    for l in text.splitlines():
        w = l.split()
        if w and w[0] in {**trimmers, **over}: w[3] = str({**trimmers, **over}[w[0]])
        lines.append(" ".join(w))
    high = block in ("tb", "cb")
    drive = ""
    for pin in {"tb": ["pin19", "pin20"], "gu": ["pin17", "pin18"]}.get(block, pins):
        on, rest = (4.5, 0) if high else (0, 4) if block == "gu" else (.05, 15)
        drive += f"V{pin} {pin} 0 " + (f"PULSE({rest} {on} {T0} 20u 20u {length})\n" if pin in pins else f"{rest}\n")
    size, hz = TONE.get(where, (0, 0))
    if where: drive += f"Vtone tone 0 {0 if plain else f'SIN(0 {size} {hz})'}\nRtone tone {where} {BEHIND[where]}\n"
    rest = "".join(t for b, t in SLIDERS.items() if b != block) + ("" if block == "bd" else "Rbd1 pin36 bdo 18k\nRbd2 bdo 0 10k\n")
    return f"""* {voice}
{models}V15 v15 0 15
V5 v5 0 5
R510 v15 v15b 10
C566 v15b 0 47u
{chr(10).join(lines)}
{drive}{rest}{BLOCKS['mix']}
{BLOCKS['amp']}
{BLOCKS['out']}
Rlow jack_low 0 10k
Rhigh jack_high 0 220k
{BLOCKS['accent']}
Vfade fade_in 0 0
Vacc ic_acc 0 {f'PULSE(0 4.5 {T0} 1u 1u {length})' if accent else 0}
{BLOCKS['fade']}
Vfc pin32 fc 0
.options method=trap rshunt=1e12 {'reltol=1e-3 abstol=1e-10 vntol=1e-5' if block == 'gu' else 'reltol=1e-4 abstol=1e-12 vntol=1e-6'}
"""
def drawn(voice, ms, **how):
    """Volts at the amplifier's output, pin 34, from the trigger on, at RATE. With the gear rule and steps of 5 us the claves came out 15 dB off and the guiro 14; with these, 54 dB or better against steps a quarter as long."""
    end = T0 + ms / 1e3
    x = spice.run(net(voice, **how), f"tran 1u {end} 0 1u", "v(pin34)")
    if x[-1, 0] < .999 * end: sys.exit(f"ngspice stopped at {x[-1, 0]:.4f} s of {end} ({voice})")
    t = T0 + np.arange(int(ms * RATE / 1e3)) / RATE
    y = np.interp(t, x[:, 0], x[:, 1]); return y - np.interp(T0 - 1e-4, x[:, 0], x[:, 1])
PLAYS = ("drumr78", "kit::tests::plays_for_a_script")
def ours(jobs):
    """The same from the plug-in's own code. Each job: voice, ms, and what differs from a plain stroke."""
    asked = []
    for voice, ms, how in jobs:
        n, before = int(ms * RATE / 1e3), int(T0 * RATE)
        size, hz = TONE.get(VOICES[voice][4], (0, 0))
        x = size * np.sin(2 * np.pi * hz * np.arange(before + n) / RATE)
        knobs = dict(voice=RUST.index(VOICES[voice][0]), second=voice in ("soft", "scratch"), accent=how.get("accent", False), before=before, length=how.get("length", LENGTH), noise=how.get("noise", False))
        asked.append(({k: float(v) for k, v in knobs.items()}, x, RATE))
    return [y[int(T0 * RATE):] for y in spice.played(Unit(), asked)]
class Unit: plays = PLAYS

def far(a, b):
    """What differs, and how much louder ours is, in dB against the drawing `a`."""
    return 10 * np.log10(np.sum((a - b) ** 2) / np.sum(a ** 2)), 10 * np.log10(np.sum(b ** 2) / np.sum(a ** 2))
def cases(names): return [(v, a) for v in names or VOICES for a in ((False, True) if v in ("bass", "rim") else (False,))]
def compare(names, ms=150):
    todo = cases(names)
    got = ours([(v, ms, {"accent": a}) for v, a in todo])
    for (v, a), x, y in zip(todo, spice.together(lambda v, a: drawn(v, ms, accent=a), todo), got):
        d, louder = far(x, y); print(f"{v + ' accented' * a:16} what differs is {d:6.1f} dB, louder by {louder:+.2f} dB; peaks {np.abs(x).max():.3f} and {np.abs(y).max():.3f} V", flush=True)
def real(names, ms=150):
    todo = cases(names)
    both = spice.together(lambda v, a, m: drawn(v, ms, accent=a, models=m), [(*c, m) for c in todo for m in (PLAIN, REAL)])
    for (v, a), x, y in zip(todo, both[::2], both[1::2]):
        d, louder = far(x, y); print(f"{v + ' accented' * a:16} with them it differs by {d:6.1f} dB, louder by {louder:+.2f} dB", flush=True)
def numbers():
    """What the tests compare with: how long, and every n-th sample. The short ones and the cymbal, whose end counts, have their own; 187 keeps clear of its tone."""
    todo = cases([]); how = [{"rim": (10, 1), "claves": (30, 4), "cymbal": (350, 187)}.get(v, (120, 64)) for v, _ in todo]
    with open(spice.ROOT / "plugins/drumr78/src/kit/ngspice.txt", "w") as f:
        for (v, a), (_, each), x in zip(todo, how, spice.together(lambda v, a, ms: drawn(v, ms, accent=a), [(*c, h[0]) for c, h in zip(todo, how)])):
            size, hz = TONE.get(VOICES[v][4], (0, 0))
            f.write(f"{v} {RUST.index(VOICES[v][0])} {int(v in ('soft', 'scratch'))} {int(a)} {size} {hz} {each}: " + " ".join(f"{y:.4g}" for y in x[::each]) + "\n")

SHEET = {"bass": (62.5, 100, .4), "high": (600, 40, .15), "low": (400, 40, .15), "conga": (208, 150, .3), "claves": (2630, 18, .15), "rim": (1480, 5, .8), "snare": (340, 60, .7), "hat": (None, 60, .4),
         "cymbal": (None, 350, .4), "maracas": (None, 20, .4), "tambourine": (None, 220, .25), "scrape": (125, None, .3), "metal": (None, 50, .35), "bell": (None, 60, .2)}
def measured(y, rings):
    """As page 15 draws it: volts from peak to peak, hertz, and ms until a tenth of them is left."""
    w = RATE // 1000 * (4 if not rings else 1)
    if rings:
        y = y - y.mean() * 0
        z = np.nonzero(np.sign(y[1:]) * np.sign(y[:-1]) < 0)[0]
        ends = [(a + 1 + np.argmax(np.abs(y[a + 1:b + 1]))) for a, b in zip(z[:-1], z[1:])]
        pp = np.abs(np.diff(y[ends])); k = int(np.argmax(pp[:6])); low = np.nonzero(pp[k:] < pp[k] / 10)[0]
        used = z[k:k + max(4, np.sum(pp[k:] > pp[k] / 30))]
        return pp[k], .5 * RATE / np.mean(np.diff(used)), ends[k + low[0] + 1] / RATE * 1e3 if len(low) else np.nan
    n = len(y) // w; p = np.ptp(y[:n * w].reshape(n, w), axis=1); k = int(np.argmax(p)); low = np.nonzero(p[k:] < p[k] / 10)[0]
    return p[k], 0, (k + low[0]) * w / RATE * 1e3 if len(low) else np.nan
def sheet(names):
    names = names or list(SHEET)
    for v, y in zip(names, ours([(v, 700, {"noise": True}) for v in names])):
        hz, ms, volts = SHEET[v]; rings = v in ("bass", "high", "low", "conga", "claves", "rim")
        V, f, end = measured(y, rings)
        print(f"{v:11} {V:.3f} V, {end:.0f} ms" + (f", {f:.1f} Hz" if rings else "") + f"   page 15: {volts} V, {ms} ms, {hz or '-'} Hz", flush=True)

if __name__ == "__main__":
    what = sys.argv[1:]
    if what[:1] == ["numbers"]: numbers()
    elif what[:1] in (["real"], ["sheet"]): {"real": real, "sheet": sheet}[what[0]](what[1:])
    else: compare(what)
