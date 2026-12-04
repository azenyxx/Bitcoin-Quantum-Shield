# BQS Native — Pending Remediation Register (created CP7)

Status: Native is FROZEN during CP7 (0-line diff vs CP6 HEAD e7c9add). Every item below is **PENDING**. Nothing here is authorized for implementation; each item requires explicit owner authorization (CP8 or later).

| ID | Item | Status | Source |
|---|---|---|---|
| F-48 … F-56 | Defined in the CP7 owner specification. **The item text was not available in the repository when this register was created, and it is not reconstructed here to avoid misstatement.** Owner/reviewer to transcribe verbatim. | PENDING — TEXT TO BE TRANSCRIBED | CP7 spec |
| F-57 | Tool-call count discrepancy for CP6 (see below) | PENDING — EXPLANATION RECORDED | CP7 spec |

## F-57 explanation (CP6 tool-call accounting)
- The CP6 report states **5** post-authorization tool calls. The delivered CP6 response stated **6** including delivery.
- Explanation: the report was written and archived *inside* the 5th call, before the file-delivery call (SendUserFile) was made. Its count therefore covered work calls 1–5 and could not include the subsequent delivery call. The chat response counted the delivery call as the 6th. The pre-authorization question call was excluded from both figures.
- Both figures are correct under their respective scopes; the defect is that the scope was not stated.
- **Historical CP6 report left unchanged** (it is in the CP6 manifest and archive).
- From CP7 onward, reports state "work calls" and "delivery calls" separately.

## References for CP8 review (not yet assessed)
- IACR ePrint 2022/346
- IACR ePrint 2024/910
