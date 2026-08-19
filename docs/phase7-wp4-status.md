# WP4 Status (live)

## Current unroutable (6) — branch trunk-redesign
- net_ch2_preamp_out (F.Cu): CH2 feedback R12/C4 horizontal, U2B op-amp to the right → inv/out traces cross at (5100,39000).
- net_mix_sum_inv (F.Cu): REGRESSION from v_mid_2 bridge. R19.2 (7700,35200) boxed.
- net_ch4_gain_wiper (B.Cu): R18.1 boxed by mix_sum_inv bus → via retry exhausted.
- net_v_mid_3 (B.Cu): RV3.1 walled by in_3 trunk x=24237 (wiper-v_mid gap).
- net_v_mid_4 (B.Cu): R2.1/C11.1 cluster walled by in_2 trunk x=3900.
- net_ch1_gain_wiper (B.Cu): REGRESSION from v_mid_2 bridge. RV1.2 walled.

## Fixed
- net_v_mid_2: GREEN via F.Cu bridge + x=9800 rail.

## Levers (all net-negative, recorded): via-retry 8→32 (6→8), route-order (6→7).

## Trunk redesign progress
- in_3 x=24237→21700 (gain-wiper gap): NET-NEGATIVE (6→7). v_mid_3 still fails
  (point moves 26287,21018 → 22650,28850), NEW ch3_gain_wiper regression. Root cause:
  RV3 pot terminals (gain 20487 / wiper 22987 / v_mid 25487) sit in 700um gaps; ANY
  in_3 vertical through the pot splits one pair (wiper-v_mid walls v_mid_3; gain-wiper
  walls ch3_gain_wiper + splits v_mid_3's cluster U1.3@17715 from C9/R24@23500-24500).
  Also: x=27000 (right of v_mid) regresses ch3_gain_wiper via v_mid_3's new copper;
  x<19587 (left of pot) collides GND1 pin2 (16510,15240).
- in_2, net_v_mid spine: NOT YET TRIED.

## KEY INSIGHT (new)
The 3 nets per pot (gain_top/gain_wiper/v_mid_n) all route B.Cu to adjacent terminals
(700um gaps). They interfere on B.Cu regardless of trunk position. Candidate fix:
move the SHORT gain_top nets (2-pad, ~3mm) to F.Cu (local to the pot), freeing B.Cu
for gain_wiper + v_mid_n. This is a layer-assignment change, not a trunk move.

## In-flight
- none. Tree clean, branch trunk-redesign at 9d6d2dc.
