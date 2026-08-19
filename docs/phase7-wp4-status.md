# WP4 Status (live)

## Current unroutable (5) — branch trunk-redesign
- net_ch2_preamp_out (F.Cu): CH2 feedback R12/C4 horizontal, U2B op-amp to the right → inv/out traces cross. Fix: R12 rotation/reorder.
- net_mix_sum_inv (F.Cu): REGRESSION from v_mid_2 bridge. R19.2 (7700,35200) boxed. Fix: goal corridor x≈11800-12500/y≈33100-35000.
- net_ch4_gain_wiper (B.Cu): R18.1 boxed by mix_sum_inv bus → via retry. Fix: free strip x≈11600-12400.
- net_v_mid_3 (B.Cu): RV3.1 walled by in_3 trunk x=24237. Fix: F.Cu bridge over in_3 (like v_mid_2).
- net_v_mid_4 (B.Cu): RV4.1 walled by in_2 trunk x=3900. Fix: F.Cu bridge over in_2 (like v_mid_2).

## Fixed (net-positive)
- net_v_mid_2: F.Cu bridge + x=9800 rail.
- 4× gain_top → F.Cu (commit ad5b9e9): 6→5, un-regressed ch1_gain_wiper.

## Trunk moves (both FAILED — trunks are pinned by pot terminals)
- in_3 x=24237→21700: NET-NEGATIVE (walls ch3_gain_wiper + splits v_mid_3 cluster).
- in_2 x=3900→4600: INVALID (collides RV4 gain terminal @5247,21018; valid left range
  x<=4047, right gap x∈[6447,6547] is 100um — too tight). So in_2 is pinned at x=3900.

## KEY INSIGHT (validated): pot-terminal B.Cu contention is the root. gain_top→F.Cu
  worked. The v_mid_n trunks (in_2/in_3) can't move (pinned by terminals), so v_mid_3/4
  need F.Cu bridges over the trunks, exactly like v_mid_2's U2.5 bridge.

## Next
1. ch2_preamp_out: R12 90° rotation (inv/out pads stack vertically).
2. mix_sum_inv: goal corridor.
3. ch4_gain_wiper: free strip.
4. v_mid_3/v_mid_4: F.Cu bridge.

## In-flight: none. Tree clean at ad5b9e9.
