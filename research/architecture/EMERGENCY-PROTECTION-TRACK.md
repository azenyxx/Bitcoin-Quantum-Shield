# H18 emergency protection reference (architecture note; no wallet code)
| Phase | Exposure | Current-consensus protection | Grover/Shor status |
|---|---|---|---|
| Unspent, key hidden (P2PKH/P2WPKH never reused; P2SH/P2WSH script hidden) | hash of key or script only | an attacker needs a private key whose public-key hash matches: ≈ 2^80 Grover for 160-bit hashes, ≈ 2^128 for P2WSH's SHA-256 (single target; multi-target lowers it) | Shor not applicable until the key is revealed [DERIVED, generic] |
| Unspent, key exposed (P2PK, reused addresses, P2TR output keys, leaked xpubs) | public key | **none against A_q** (Shor). Taproot outputs are exposed by construction | broken |
| Publication (spend in mempool or at a miner) | key + signature revealed | classical spends: none against a fast A_q. PQB-family vault: ≈ 64 Grover bits (QSEC) during the window | — |
| After witness disclosure | one witness | PQB: one witness, ever. Re-spending the same script costs about 19 bits (UPSTREAM) | — |
| Reorg / interrupted signing | witness public for longer | rebroadcast the identical tx; never re-grind (THREAT-MODEL v0.2–0.3) | — |

**Migration risk:** moving exposed-key coins requires one spend from the exposed key, which is vulnerable during that spend if A_q is fast. Hiding a key protects only *until* it is spent. **It is not complete post-quantum spending security.**

**Defensive tools buildable independently of QSEC 128 (candidates for PIVOT-B; not authorised):**
- **(1)** An exposure scanner for the user's own UTXOs: reuse, P2PK, P2TR, xpub exposure.
- **(2)** A migration planner that moves funds to fresh hash-hidden outputs with one-spend hygiene.
- **(3)** An opt-in PQB-family vault (~64-bit) for publication-window protection.
- **(4)** Spend-path hygiene: no key reuse, and descriptor checks that exclude key-path-exposed types.
- **(5)** Monitoring for unexpected spends.
