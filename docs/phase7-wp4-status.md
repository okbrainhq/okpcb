# WP4 Status (live)

## Current unroutable (4) — branch trunk-redesign (was 6 at session start)
- net_mix_sum_inv (F.Cu): REGRESSION from v_mid_2 bridge. R19.2 (7700,35200) boxed.
- net_ch4_gain_wiper (B.Cu): R18.1 boxed by mix_sum_inv bus → via retry.
- net_v_mid_3 (B.Cu): RV3.1 (25487,21018) walled by in_3 trunk x=24237.
- net_v_mid_4 (B.Cu): RV4.1 (11047,21018) walled by in_2 trunk x=3900.

## Fixed (net-positive milestones, all committed)
- net_v_mid_2: F.Cu bridge + x=9800 rail.
- 4× gain_top → F.Cu (ad5b9e9): 6→5, un-regressed ch1_gain_wiper.
- CH2 R12/C4 180° rotation + ch2_gain_top kept B.Cu (fad694e): 5→4, fixed
  ch2_preamp_out. KEY: mixed layer assignment (ch2_gain_top stays B.Cu).

## Failed levers (recorded): via-retry 8→32 (6→8), route-order (6→7),
  in_3 x=24237→21700 (6→7), in_2 x=3900→4600 (invalid: RV4 gain @5247),
  R12/C4 rotation WITHOUT ch2_gain_top-B.Cu (5→5 cascade to ch2_gain_top).

## KEY INSIGHTS
1. Pot-terminal B.Cu contention is the root; gain_top→F.Cu thins it.
2. Mixed layer assignment works (gain_top F.Cu, but ch2_gain_top B.Cu when the F.Cu
   channel is blocked).
3. F.Cu bridge (v_mid_2 U2.5 pattern) is the way to cross a trunk on B.Cu.

## Next (advisor order)
1. mix_sum_inv: hand-author all-F.Cu (R19.2->C13.1 diagonal + U3.2 via y=32250) —
   retry now that gain_top freed B.Cu.
2. ch4_gain_wiper: free strip x≈11600-12400 via.
3. v_mid_3/v_mid_4: F.Cu bridge over in_3/in_2 (like v_mid_2).

## In-flight: none. Tree clean at fad694e.
