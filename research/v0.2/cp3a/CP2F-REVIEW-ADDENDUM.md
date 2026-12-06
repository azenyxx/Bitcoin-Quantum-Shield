# CP2F review addendum (F-V02-032 … 036)
CP2F artifacts and V1–V7 are unchanged.

| Finding | Disposition |
|---|---|
| F-V02-032 | **Fixed in CP3A.** The CP2F bridge spoke of "some input spending an honest output". CP3A uses the canonical target-designated output (i, tx, w), the challenger's TxOut_i, input j referencing outpoint_i, dispatch by the canonical scriptPubKey, and extraction directly from w with no search (Theorem A1-INC). |
| F-V02-033 | **Primary model is now K = L,** with keys preassigned before seed generation. Post-keygen selection is excluded. K > L only under a selection map that is seed- and oracle-independent (CP3A-ASSUMPTIONS §1). |
| F-V02-034 | **Accepted.** In V7 every acceptance decision is an exact rational comparison. Its "supervisor reproduction" check and its log₂ columns are floating-point **display** items: the reproduction check is informational even though it was counted among the 107, and the CP2F `lg(0)` crash was a display regression only. V7 is **not** modified. cp3a_evidence.py re-certifies the maximum exactly (≤ 6 × 10^-7) and checks that V7 is byte-identical to its manifest entry. |
| F-V02-035 | **Accepted.** CP3A separates logical inclusion (always, for a conformant verifier) from the pre-disclosure bound (under 𝒜 only), implementation conformance and consensus applicability. |
| F-V02-036 | **Accepted.** Joint statistical distance is separated from marginal statistics, and assessed entropy from output uniformity (CP3A-ASSUMPTIONS §2). |
