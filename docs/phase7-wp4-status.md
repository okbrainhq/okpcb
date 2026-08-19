# WP4 Status (live)

## Current unroutable (4) — branch trunk-redesign, tree clean
- net_mix_sum_inv: R19.2 boxed (F.Cu) / via retry exhausted (B.Cu).
- net_ch4_gain_wiper: R18.1 via retry exhausted.
- net_v_mid_3: RV3.1 walled by in_3 x=24237.
- net_v_mid_4: RV4.1 walled by in_2 x=3900.

## GREEN (3 of 5)
- net_v_mid_2 (5afc757), net_ch2_preamp_out (fad694e), net_ch1_gain_wiper (ad5b9e9).

## Prescribed per-net actions — every one recorded, all net-neutral/negative
1. via-retry 8->32 global = 6->8; route-order flip = 6->7.
2. ch4_gain_wiper F.Cu flip = 4->4 (net_gnd C8.2 F.Cu-boxed); + x=8500 corridor jog = 4->5
   (ch4_gain_top + ch3_gain_wiper regress).
3. mix_sum_inv all-F.Cu hand-author = 4->7 (ch3_gain_wiper + net_gnd regress).
4. mix_sum_inv -> B.Cu (is_b_net, via-sharing) = "via retry exhausted" (4->4, R19.2 via
   boxed). Distinct from (3).
5. v_mid_4 F.Cu bridge over in_2 = 23 collisions: blocked by in_4 trunk y=27600 +
   net_vmid spine x=5100 + spur_b2 + htr_vmid_s23 + htr_in4_join — NOT just in_2.
6. v_mid_3 F.Cu bridge over in_3 = blocked BOTH ways: left via-rail's B.Cu trunk crosses
   in_3 x=24237; right via-rail's F.Cu stubs cross htr_in3_join/stub (x=22500..24237,
   y=24300..27000) — first-session coords htr_vm3_b@22350,25050 etc.

## Conclusion
The hand-authored trunks (mixout x=11500, in_2 x=3900, in_3 x=24237 + its F.Cu join/stub,
in_4 y=27600, n_vmid spine y=29800 + spurs) interlock on BOTH layers around the pot
terminals + summing node. Every per-net lever (6 distinct) is net-neutral or net-negative.
Only a coordinated trunk redesign (reserve a per-pot corridor) can unlock the remaining 4.
