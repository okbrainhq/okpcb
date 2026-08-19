# WP4 Status (live)

## Current unroutable (4) — tree clean at branch trunk-redesign
- net_mix_sum_inv (F.Cu): R19.2 (7700,35200) boxed. Regression from v_mid_2 bridge.
- net_ch4_gain_wiper (B.Cu): R18.1 (9300,28600) boxed → via retry exhausted.
- net_v_mid_3 (B.Cu): RV3.1 (26287,21018) walled by in_3 trunk x=24237.
- net_v_mid_4 (B.Cu): RV4.1 (11047,21018) walled by in_2 trunk x=3900.

## GREEN (3 of original 5 target nets)
- net_v_mid_2 (F.Cu bridge, 5afc757), net_ch2_preamp_out (R12/C4 rot, fad694e),
  net_ch1_gain_wiper (gain_top->F.Cu, ad5b9e9).

## Complete lever results (all net-neutral or net-negative — whack-a-mole proven)
1. via-retry 8->32 global: 6->8. route-order flip: 6->7.
2. mix_sum_inv all-F.Cu hand-author: green but 4->7 (ch3_gain_wiper + net_gnd regress).
3. ch4_gain_wiper F.Cu flip: ch4 fixed but net_gnd C8.2 F.Cu-boxed (4->4). Power-net via
   bump does NOT help (stub boxed, not via-site scarcity).
4. ch4_gain_wiper hand-author with x=8500 corridor jog (fixes ch4 + net_gnd together):
   regresses ch4_gain_top + ch3_gain_wiper (4->5). REVERTED.

## Root cause
Pot-terminal + summing-node regions are over-constrained on BOTH layers; every copper
change cascades regressions through the maze's via-placement + Prim ordering.

## Next
- The per-net lever space is exhausted (all net-negative). Remaining path is the
  coordinated trunk redesign (reserve a per-pot-terminal corridor), which needs
  advisor sign-off (large/risky).
