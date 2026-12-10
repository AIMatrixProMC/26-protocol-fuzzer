# Implementation notes — Protocol Fuzzer

## What works now

- Builds a real VarInt-framed Minecraft **handshake + status request** for protocol 767 (1.21.4).
- Splits the byte stream back into frames and reports payload sizes.
- Applies five deterministic, seeded mutations:
  - single bit flip
  - truncation
  - frame-length lie (declared length > bytes present)
  - invalid packet id
  - over-long VarInt append
- Prints an offset / hex / ASCII hexdump for the base packet and every mutant.
- Writes each mutant to `out/<strategy>.bin` plus `out/report.txt`.
- Same seed produces the same bytes, so a sample is reproducible.
- `cargo test` covers VarInt round-trips, framing, hexdump, and mutation determinism.

No network connection is made and no external crates are used (stdlib only, edition 2021).

## Next 5 steps (from README)

1. Add a spec-driven packet model/codegen for all five connection states (handshake → status → login → configuration → play).
2. Add a tokio TCP transport that sends the generated corpus to a local Paper/Velocity target with per-worker seeds.
3. Expand the mutation engine with NBT depth bombs, negative lengths, oversized strings, compression mismatches, and state-machine violations.
4. Add crash/desync observation (connection reset, log signatures, teleport-confirm and inventory echo diffing).
5. Add delta-debugging minimisation, stack-hash dedupe, JSON/HTML findings, and a CI regression replay gate.

## Run

```bash
cargo run -- sample
cargo run -- sample 12345
cargo test
```
