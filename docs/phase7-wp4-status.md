# WP4 Status (live)

## Current unroutable (6)
- net_ch2_preamp_out (F.Cu): CH2 feedback R12/C4 horizontal, U2B op-amp to the right → inv/out traces cross at (5100,39000).
- net_mix_sum_inv (F.Cu): REGRESSION from v_mid_2 bridge. R19.2 (7700,35200) boxed (maze-ordering cascade; R19.2 can reach R20.2 via y=34600 detour but Prim tries C13.1 first).
- net_ch4_gain_wiper (B.Cu): R18.1 (9300,28600) boxed by mix_sum_inv bus → via retry exhausted.
- net_v_mid_3 (B.Cu): RV3.1 (25487,21018) walled by in_3 trunk x=24237.
- net_v_mid_4 (B.Cu): R2.1/C11.1 cluster walled by in_2 trunk x=3900.
- net_ch1_gain_wiper (B.Cu): REGRESSION from v_mid_2 bridge. RV1.2 (23787,49720) walled.

## Fixed
- net_v_mid_2: GREEN via F.Cu bridge over mixout x=11500 (U2.5 via at 10800,40905)
  + x=9800 rail to RV2.1 annular ring. Commit 5afc757.

## Key facts (for resume)
- B.Cu JOG underpass for U2.5 is BLOCKED: hvia_vmid_u3 (11200,30365) + v_mid spine
  (y=29800) sandwich the y<31000 lane (165um gap < 600um needed). Over-the-top hits
  MH2 (12747,45720) + INPUT1 (26670,58420). So F.Cu bridge is the only U2.5 crossing.
- ch1_gain_wiper hand-authoring hits INTERLOCKING walls: v_mid_2 left rail (x=1500
  spine y=37200-45500 + rv21 y=44500 x=1500-9800), net_v_mid spine (y=29800)+spurs
  (x=5100/6400/11200)+via (11200,30365), mixout (x=11500 y=31000-53340 + y=53340
  x=3810-11500 + x=3810 y=53340-63500), OUTPUT1 (x=2910-4710), in_2 (x=3900
  y=14600-38000). Every B.Cu escape (under/over/left) hits one of these.
- Debug helpers committed: IMIX_DEBUG_ROUTE (grid dump), IMIX_DEBUG_OBST (obstacle
  dump), DRC diagnostic object printing.

## Next steps (priority order)
1. Reconcile ch1_gain_wiper + mix_sum_inv regressions. Options: (a) F.Cu route for
   ch1_gain_wiper (B.Cu is walled); (b) re-route v_mid_2 left rail to free the x=1500
   corridor; (c) hand-author mix_sum_inv 7-pad F.Cu route with R19.2 -> R20.2 via
   y=34600 detour (avoid R18.1/R25.2/R20.1 pad boxes).
2. v_mid_4 (spine shares x=1500 corridor), v_mid_3, ch2_preamp_out, ch4_gain_wiper.
3. At 0 unroutable -> WP5 (planes, checks, exports, fab-check, determinism, fixture).

## In-flight experiments
- none (all reverted/committed clean).
