# Consensus delta v0.2 (NOT for any network)
1. Witness v3, program 32 B (BQS-256-REFERENCE) or 40 B (BQS-320-HIGH). Any other v3 length is **rejected** (harness rule; today it would be anyone-can-spend).
2. Exact witness item count 3. Signature length 7,856 / 29,792 B (profile-restricted). Strict leaf template. Control block: version byte + 32·k or 40·k bytes, k ≤ 32. Witness ≤ 33,000 B per input.
3. The signature witness item is consumed by the rule and never placed on a Script stack, so it is exempt from MAX_SCRIPT_ELEMENT_SIZE (520 B) under this rule only.
4. Exactly one SLH-DSA verification per native input. Failure is fail-closed (harness maps it to SCRIPT_ERR_UNKNOWN_ERROR; a real implementation needs dedicated error codes). No OP_SUCCESS, no unknown-version success, no classical fallback.
5. All spent outputs are required (harness: supplied with the job; node: UTXO set).
6. **Outside the verified scope (not executed in the harness):**
   - CheckTransaction (MoneyRange, duplicate inputs, empty vin/vout)
   - weight limits at tx and block level
   - UTXO lookup
   - standardness
   - block-level sigop/validation budgets

   Example: the 16-input 320 transaction (481,426 WU) exceeds the 400,000 WU standardness limit.
