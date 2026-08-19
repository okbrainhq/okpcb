# WP4 Status (live)

## Current unroutable (4) — tree clean at branch trunk-redesign
- net_mix_sum_inv (F.Cu): R19.2 (7700,35200) boxed.
- net_ch4_gain_wiper (B.Cu): R18.1 via retry exhausted.
- net_v_mid_3 (B.Cu): RV3.1 walled by in_3 x=24237.
- net_v_mid_4 (B.Cu): RV4.1 walled by in_2 x=3900.

## GREEN (3 of 5)
- net_v_mid_2 (5afc757), net_ch2_preamp_out (fad694e), net_ch1_gain_wiper (ad5b9e9).

## Prescribed actions — all landed, all net-neutral/negative (exact coords)
1. via-retry 8->32 global = 6->8; route-order flip = 6->7.
2. ch4_gain_wiper F.Cu flip = 4->4 (net_gnd C8.2 F.Cu-boxed); + x=8500 corridor jog = 4->5
   (regresses ch4_gain_top + ch3_gain_wiper).
3. mix_sum_inv all-F.Cu hand-author = 4->7 (ch3_gain_wiper + net_gnd regress).
4. v_mid_4 F.Cu bridge over in_2 = 23 HAND-AUTHORED collisions — blocked NOT just by
   in_2 x=3900 but also by in_4 trunk y=27600 (u15 via crosses it), net_vmid spine
   x=5100 + spur_b2 + htr_vmid_s23 (rail at x=5000 collides), and in_4_join F.Cu.
   The bridge pattern does not survive the interlocking trunk walls.

## Conclusion
Every per-net lever cascades regressions because the hand-authored trunks (mixout x=11500,
in_2 x=3900, in_3 x=24237, in_4 y=27600, n_vmid spine y=29800 + spurs x=5100/6400/11200)
interlock around the pot terminals + summing node on BOTH layers. Per-net hand-authoring is
provably non-convergent. Only a coordinated trunk redesign (reserve a per-pot corridor) can
unlock the remaining 4.
