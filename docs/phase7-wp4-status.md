# WP4 Status (live)

## Current unroutable (6)
- net_ch2_preamp_out (F.Cu): CH2 feedback R12/C4 horizontal, U2B op-amp to the right → inv/out traces cross at (5100,39000).
- net_mix_sum_inv (F.Cu): REGRESSION from v_mid_2 bridge. R19.2 (7700,35200) boxed.
- net_ch4_gain_wiper (B.Cu): R18.1 boxed by mix_sum_inv bus → via retry exhausted.
- net_v_mid_3 (B.Cu): RV3.1 walled by in_3 trunk x=24237.
- net_v_mid_4 (B.Cu): R2.1/C11.1 cluster walled by in_2 trunk x=3900.
- net_ch1_gain_wiper (B.Cu): REGRESSION from v_mid_2 bridge. RV1.2 walled.

## Fixed
- net_v_mid_2: GREEN via F.Cu bridge over mixout x=11500 + x=9800 rail. Commit 5afc757.

## KEY FINDING: hand-authoring is whack-a-mole (proven)
- v_mid_2 bridge (green) → regresses ch1_gain_wiper + mix_sum_inv (5→6).
- mix_sum_inv hand-author (green, all-F.Cu: R19.2→C13.1 diagonal + U3.2 via y=32250)
  → regresses ch3_gain_wiper + net_gnd via "via retry exhausted" (6→7). REVERTED.
- Root cause: the hand-authored trunks (mixout x=11500, in_2 x=3900, in_3 x=24237,
  in_4 y=27600, net_v_mid spine y=29800 + spurs x=5100/6400/11200 + via 11200,30365)
  collectively enclose the pot-terminal region. The maze's via placement + Prim
  ordering is so sensitive that ANY hand-authored copper cascades regressions.

## Geometry walls (verified, exact)
- B.Cu JOG underpass (advisor alt for U2.5): BLOCKED by hvia_vmid_u3 (11200,30365) +
  net_v_mid spine (y=29800) sandwich (165um gap < 600um needed); over-the-top hits
  MH2 (12747,45720) + INPUT1 (26670,58420).
- ch1_gain_wiper B.Cu: interlocked by v_mid_2 left rail (x=1500 y=37200-45500 + rv21
  y=44500 x=1500-9800), net_v_mid spine/spurs, mixout, OUTPUT1 (x=2910-4710), in_2
  (x=3900 y=14600-38000).

## Next steps
- RECOMMENDED: coordinated trunk redesign — reserve a dedicated B.Cu corridor per pot
  terminal (RV1-4) by re-routing in_2/in_3/mixout/n_vmid trunks, THEN let the maze
  close v_mid_3/4 + gain nets without hand-authoring.
- Per-net hand-authoring alone is NOT converging (proven net-negative).

## In-flight experiments
- none (all reverted/committed clean). Tree clean at HEAD 42ef26b.
