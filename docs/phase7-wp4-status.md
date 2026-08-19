# WP4 Status (live)

## Current unroutable (4)
- net_mix_sum_inv (F.Cu): R19.2 (7700,35200) boxed. Regression from v_mid_2 bridge.
- net_ch4_gain_wiper (B.Cu): R18.1 (9300,28600) boxed → via retry exhausted.
- net_v_mid_3 (B.Cu): RV3.1 (26287,21018) walled by in_3 trunk x=24237.
- net_v_mid_4 (B.Cu): RV4.1 (11047,21018) walled by in_2 trunk x=3900.

## GREEN (was in original 5-residual set)
- net_v_mid_2: F.Cu bridge over mixout x=11500 + x=9800 rail (commit 5afc757).
- net_ch2_preamp_out: rotate CH2 feedback R12/C4 180° (commit fad694e).
- net_ch1_gain_wiper: un-regressed via gain_top→F.Cu (commit ad5b9e9).

## Proven net-neutral/negative levers (advisor's fixes, tried this session)
1. ch4_gain_wiper F.Cu flip: fixes ch4_gain_wiper BUT regresses net_gnd (4->4). net_gnd's
   C8.2 (5100,22500) via-stub is BOXED on F.Cu by the ch4 nets' F.Cu routes (a staircase
   of traces at x=4050..7150, y=22050..23950), NOT by via-site scarcity — so bumping via
   candidates (8->32 for power nets) does NOT help. REVERTED.
2. (prior session) via-retry 8->32 globally: 6->8, net-negative. route-order flip: 6->7.
3. (prior session) mix_sum_inv all-F.Cu hand-author: green for mix_sum_inv but regresses
   ch3_gain_wiper + net_gnd (4->7) — its F.Cu traces block B.Cu nets' via-stubs. REVERTED.

## Root cause
Hand-authored trunks (mixout x=11500, in_2 x=3900, in_3 x=24237, in_4 y=27600, net_v_mid
spine y=29800 + spurs x=5100/6400/11200 + via 11200,30365) enclose the pot-terminal
region; the summing-node region (mix_sum_inv + gain_wiper + gnd) is congested on BOTH
layers, so ANY copper change cascades regressions via the maze's via-placement + Prim
ordering.

## Next steps
- RECOMMENDED: coordinated trunk redesign (reserve a per-pot-terminal corridor).
- Remaining untried: mix_sum_inv via B.Cu hop; v_mid_3/v_mid_4 F.Cu bridges over in_3/in_2.

## In-flight
- none (tree clean at HEAD f5a497e, branch trunk-redesign).
