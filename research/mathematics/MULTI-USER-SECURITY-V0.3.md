# Multi-User Security v0.3 (S4/S5)

- **Reduction (G side).** Guessing the attacked user gives Adv_MU ≤ U·Adv_SU. This assumes independent honest key generation and per-user domain separation (PK.seed, ADRS, BQS context). The guarantee loses log2 U bits:
  - U = 2^10 → 10 bits; 2^20 → 20; 2^30 → 30; 2^40 → 40.
  - Adv_SU is NE, so every multi-user guarantee is **NE**.
  - Illustratively, *if* G_SU were 128, the guarantee would be 118, 108, 98 or 88 bits. HYPOTHETICAL.
- **Generic attacks (A side; MATHEMATICALLY DERIVED, idealized).**
  - H_msg, F, H and T are keyed by the per-user PK.seed (H_msg also by PK.root). One query is tied to one user, so idealized Grover search gains nothing from U targets (change 0 bits).
  - This is an attack-side statement only. It does **not** remove the reduction loss.
- **H320 commitments are not keyed per user.** Multi-target search over revealed roots or nodes applies directly: (320 − log2 T)/2 = 160 / 155 / 150 / 145 / 140 for T = 1, 2^10 … 2^40 (A side, idealized; ignores the cost of membership testing and QRAM).
- **Counts are separate (S5).** Keys K, UTXOs, distinct roots R, revealed intermediate nodes N_rev and signatures q are distinct inputs. The commitment target count is T = R + N_rev; signing exposure depends on q per key; reduction loss depends on K.
