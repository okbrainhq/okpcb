# WP4 Status (live)

## Current unroutable (6)
- net_ch2_preamp_out (F.Cu): CH2 feedback R12/C4 horizontal, U2B op-amp to the right → inv/out traces cross at (5100,39000).
- net_mix_sum_inv (F.Cu): REGRESSION from v_mid_2 bridge. R19.2 (7700,35200) boxed.
- net_ch4_gain_wiper (B.Cu): R18.1 boxed by mix_sum_inv bus → via retry exhausted.
- net_v_mid_3 (B.Cu): RV3.1 (25487,21018) walled by in_3 trunk x=24237.
- net_v_mid_4 (B.Cu): R2.1/C11.1 cluster walled by in_2 trunk x=3900.
- net_ch1_gain_wiper (B.Cu): REGRESSION from v_mid_2 bridge. RV1.2 (23787,49720) walled.

## Fixed
- net_v_mid_2: GREEN via F.Cu bridge over mixout x=11500 + x=9800 rail. Commit 5afc757.

## KEY FINDING: hand-authoring + maze levers are ALL whack-a-mole (proven, recorded)
- v_mid_2 bridge (green) → regresses ch1_gain_wiper + mix_sum_inv (5→6).
- mix_sum_inv hand-author (green) → regresses ch3_gain_wiper + net_gnd (6→7). REVERTED.
- LEVER 1 (via-site retry 8→32 candidates, max_attempts 8→16x): "via retry exhausted"
  gone, but NEW "no path" regressions net_ch2_gain_wiper + net_v_mid_1 +
  net_ch3_gain_wiper (6→8). The wider greedy via search picks sites that block other
  trunks. REVERTED.
- LEVER 2 (route mix_sum_inv + ch1_gain_wiper FIRST): fixes those 2, but regresses
  net_ch4_preamp_inv + net_ch4_preamp_out + net_ch4_gain_top + net_ch3_gain_wiper
  (6→7). REVERTED.

## Conclusion
The maze's greedy per-net via placement + Prim trunk ordering is the binding
constraint, not the candidate count or order. ANY copper change or reorder just
shuffles which nets fail. The hand-authored B.Cu trunks (in_2 x=3900, in_3 x=24237,
mixout x=11500, net_v_mid spine y=29800 + spurs x=5100/6400/11200 + via 11200,30365)
collectively enclose the 4 pot-terminal rows, so there is no globally-routable B.Cu
ordering under the current trunk geometry.

## Next: coordinated trunk redesign (advisor sign-off requested)
Checkpoint branch `trunk-redesign` from e06d105. One trunk at a time, full run after
each. Candidates:
  1. in_3 vertical x=24237 → x=22000 (gain-wiper gap) or around RV3.
  2. in_2 vertical x=3900 → x=4600 (widen left column for v_mid_4).
  3. net_v_mid spine y=29800 → shift to free the y<31000 underpass.
  4. mixout stays (U2.5 already bridges F.Cu).
  F.Cu nets (ch2_preamp_out, mix_sum_inv, ch4_gain_wiper) need placement/orientation
  fixes, not trunk moves.

## In-flight experiments
- none (all reverted/committed clean). Tree clean at HEAD e06d105.
