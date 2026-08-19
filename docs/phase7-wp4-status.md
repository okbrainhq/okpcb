# WP4 Status (live)

## Current unroutable (6)
- net_ch2_preamp_out (F.Cu): CH2 feedback R12/C4 horizontal, U2B op-amp to the right → inv/out traces cross at (5100,39000).
- net_mix_sum_inv (F.Cu): REGRESSION from v_mid_2 bridge. R19.2 (7700,35200) boxed by mixout stub (7700,31600) + R20/R20.1.
- net_ch4_gain_wiper (B.Cu): R18.1 (9300,28600) boxed by mix_sum_inv bus → via retry exhausted.
- net_v_mid_3 (B.Cu): RV3.1 (25487,21018) walled by in_3 trunk x=24237.
- net_v_mid_4 (B.Cu): R2.1/C11.1 cluster walled by in_2 trunk x=3900.
- net_ch1_gain_wiper (B.Cu): REGRESSION from v_mid_2 bridge. RV1.2 (23787,49720) walled (maze-ordering cascade via ch1_gain_top).

## Fixed
- net_v_mid_2: GREEN via F.Cu bridge over mixout x=11500 (U2.5 via at 10800,40905)
  + x=9800 rail to RV2.1 annular ring. Commit 5afc757.

## Key facts (for resume)
- B.Cu JOG underpass for U2.5 is BLOCKED: hvia_vmid_u3 (11200,30365) + v_mid spine
  (y=29800) sandwich the y<31000 lane (165um gap < 600um needed). Over-the-top hits
  MH2 (12747,45720) + INPUT1 (26670,58420). So F.Cu bridge is the only U2.5 crossing.
- Debug helpers committed: IMIX_DEBUG_ROUTE (grid dump), IMIX_DEBUG_OBST (obstacle dump).

## Next steps
1. Hand-author net_ch1_gain_wiper: R19.1 (6700,35200) -> RV1.2 (22987,49720).
   Via at (7000,40000) (NOT near hvia_vmid_22 @6400,36600); trunk up x=7000, over
   y=54000 (>mixout top 53340), down x=22987. [advisor]
2. Hand-author net_mix_sum_inv: 7 pads. R19.2 via B.Cu hop (offset >=700um), or
   route R19.2 up x=7700 -> detour y=34600 -> R20.2. Avoid R18.1 (9300,28600),
   R25.2 (10300,31600), R20.1 (9300,35200) pad boxes.
3. Then v_mid_4, v_mid_3, ch2_preamp_out, ch4_gain_wiper.
4. At 0 unroutable -> WP5.

## In-flight experiments
- none (all reverted/committed clean).
