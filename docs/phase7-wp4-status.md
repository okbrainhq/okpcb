# WP4 Status (live)

## Current unroutable (4) — branch trunk-redesign (was 6 at session start)
- net_mix_sum_inv (F.Cu): R19.2 (7700,35200) boxed. all-F.Cu hand-author is
  net-negative (4→7): its F.Cu traces block the F.Cu via STUBS of B.Cu nets
  (ch2/ch3_gain_wiper, net_gnd) in the same summing-node region.
- net_ch4_gain_wiper (B.Cu): R18.1 boxed by mix_sum_inv bus → via retry.
- net_v_mid_3 (B.Cu): RV3.1 walled by in_3 trunk x=24237.
- net_v_mid_4 (B.Cu): RV4.1 walled by in_2 trunk x=3900.

## Fixed (net-positive, committed)
- net_v_mid_2: F.Cu bridge + x=9800 rail.
- 4× gain_top → F.Cu (ad5b9e9): 6→5, un-regressed ch1_gain_wiper.
- CH2 R12/C4 180° rotation + ch2_gain_top kept B.Cu (fad694e): 5→4, fixed ch2_preamp_out.

## KEY INSIGHTS
1. Pot-terminal B.Cu contention is the root; gain_top→F.Cu thins it.
2. Mixed layer assignment works (gain_top F.Cu, ch2_gain_top B.Cu).
3. F.Cu bridge is the way to cross a trunk on B.Cu (v_mid_2 pattern).
4. mix_sum_inv is F.Cu in the summing-node region where B.Cu nets need F.Cu via
   stubs — hand-authoring it all-F.Cu is fundamentally net-negative.

## Next (advisor order)
1. mix_sum_inv: use goal corridor x≈11800-12500/y≈33100-35000 (B.Cu hop for R19.2,
   NOT all-F.Cu) — or leave to maze with a smaller nudge.
2. ch4_gain_wiper: free strip x≈11600-12400 via.
3. v_mid_3/v_mid_4: F.Cu bridge over in_3/in_2 (like v_mid_2).

## In-flight: none. Tree clean at fad694e.
