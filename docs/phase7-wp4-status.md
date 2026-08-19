# WP4 Status (live)

## Current unroutable (5) — branch trunk-redesign (PROGRESS: was 6)
- net_ch2_preamp_out (F.Cu): CH2 feedback R12/C4 horizontal, U2B op-amp to the right → inv/out traces cross. Fix: R12 rotation/reorder.
- net_mix_sum_inv (F.Cu): REGRESSION from v_mid_2 bridge. R19.2 (7700,35200) boxed. Fix: goal corridor x≈11800-12500/y≈33100-35000.
- net_ch4_gain_wiper (B.Cu): R18.1 boxed by mix_sum_inv bus → via retry. Fix: free strip x≈11600-12400.
- net_v_mid_3 (B.Cu): RV3.1 (25487,21018) walled by in_3 trunk x=24237.
- net_v_mid_4 (B.Cu): RV4.1 (11047,21018) walled by in_2 trunk x=3900.

## Fixed (net-positive milestones)
- net_v_mid_2: GREEN via F.Cu bridge + x=9800 rail.
- 4× gain_top: moved B.Cu→F.Cu (PTH annuli reachable on F.Cu, no vias). This also
  UN-REGRESSED ch1_gain_wiper (v_mid_2 bridge regression). Commit ad5b9e9. 6→5.

## Levers tried (all net-negative, recorded): via-retry 8→32, route-order,
  in_3 x=24237→21700.

## KEY INSIGHT (validated): pot-terminal B.Cu contention is the root; moving short
  gain_top to F.Cu thins it. gain_wiper + v_mid_n stay B.Cu (long trunks).

## Next steps (advisor order)
1. in_2 x=3900→4600 for v_mid_4 (now fails at RV4.1, was cluster-via before gain_top
   change — cluster now routes, only the pot terminal is walled).
2. v_mid_3: in_3 still blocks RV3.1; may need F.Cu bridge over in_3 like v_mid_2.
3. F.Cu nets: ch2_preamp_out (R12 rotation), mix_sum_inv (goal corridor),
   ch4_gain_wiper (free strip).

## In-flight
- none. Tree clean, branch trunk-redesign at ad5b9e9.
