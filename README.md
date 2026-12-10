# Minecraft Protocol Fuzzer

> **Status:** working implementation with tests where applicable. Notes: [IMPLEMENTATION.md](IMPLEMENTATION.md).

> **One-liner:** Blast a server with malformed, truncated, and deeply-nested packets — then get a deduped, minimized crash report before an attacker does.
> **Tier:** Technical Tools
> **Difficulty:** ★★★★☆
> **Est. time:** 6 weeks part-time
> **Stack:** Rust (tokio + bytes) driven by a parsed minecraft.wiki protocol spec (handshake → status → login → configuration → play), snapshot-based desync detection, JSON + HTML findings.

## Why this project
Big SMP servers push thousands of concurrent players through one Netty pipeline. A single malformed packet — a varint overflow, a negative array length, a 2 GB NBT tag depth bomb, a packet sent in the wrong state — can stall the main thread, drop the connection pool, or crash the process. For a server running a no-rules economy, ten minutes of downtime is a duping window: rollbacks, item dupe rumors, and staff scramble. Crashes and desyncs are not theoretical; they are the cheapest attack surface a griefing client has.

Server teams fix these reactively — a player reports a kick, someone greps the log, a Paper build gets updated three weeks later. A spec-driven fuzzer inverts that: run it nightly against your exact Paper build plus your exact plugin set, and you find the crash in CI instead of at 2 AM. Because the fuzzer targets *your* stack, it also catches plugin-level validation gaps (a plugin's custom packet handler trusting a client-supplied length) that vanilla fuzzing never reaches.

This project proves three things employers care about: you can read a wire protocol spec and implement it byte-exactly (VarInt framing, compression thresholds, state transitions), you think like an adversary and about failure modes, and you can build tooling that produces actionable output (stack-trace hash dedupe, minimized repros, regression replay) rather than a wall of noise. Fuzzing a protocol that a live economy depends on is a strong signal of engineering maturity.

## Features
- [ ] Spec-driven packet model generated from minecraft.wiki protocol tables for protocol version 1.21.4 (all 5 connection states)
- [ ] Grammar-aware mutation engine: bit flips, truncation, wrong packet IDs, VarInt overflow/underflow, negative lengths, oversized strings
- [ ] NBT depth bombs, UTF-8 overlong sequences, compression-threshold mismatches, and post-decode invariant violations
- [ ] State-machine-aware fuzzing — mostly legal packets per state, then deliberately illegal ones (send a `ClickWindow` during login)
- [ ] Target profiles: vanilla, Paper, Velocity — configured protocol version, compression threshold, and online/offline mode
- [ ] Crash detection from three signals: connection reset, server log signature scrape, and watchdog/TPS-drop monitors
- [ ] Desync detection: teleport-confirm mismatches, inventory slot echo diffing, held-item and position drift
- [ ] Parallel workers over tokio with a deterministic seeded RNG so every run is reproducible
- [ ] Corpus store with automatic minimization — shrink a crashing input to the smallest byte sequence that still reproduces
- [ ] One-command repro: emits a `.bin` payload plus the exact handshake sequence needed to trigger it
- [ ] Crash reports with severity, suspected subsystem, stack-trace hash, and cross-run dedupe
- [ ] Regression mode: replay the full corpus against a new Paper build or plugin update before deploying
- [ ] CI integration with exit codes and a JSON artifact for PR gating
- [ ] Optional companion Paper plugin that reports tick stalls and thrown exceptions back to the fuzzer over a local socket

## Architecture
```mermaid
flowchart TD
    A["Protocol spec tables (1.21.4)"] --> B["build.rs codegen: packet structs + state machine"]
    B --> C["Mutation engine (seeded RNG + corpus)"]
    C --> D["tokio TCP transport: framing + compression"]
    D --> E(("Target server: Paper / Velocity"))
    E --> F["Observer: log scrape + TPS watchdog"]
    F --> G{Crash or desync?}
    G -->|Yes| H["Minimizer + crash report (stack hash)"]
    G -->|No| C
    H --> I["Findings store: corpus/ + JSON + HTML"]
```

## Tech stack
| Layer | Choice | Why this one |
|---|---|---|
| Language | Rust 1.83 | Byte-level control, fearless concurrency for parallel workers, no GC pauses skewing timing-sensitive desync checks |
| Async runtime | tokio (multi-thread) | One task per fuzz worker, shared cancellation, mature TCP stack |
| Byte handling | `bytes` + `nom`-style manual decoding | Packet codecs need slice-level parsing without copies |
| Spec source | minecraft.wiki (formerly wiki.vg) protocol tables + `build.rs` codegen | Byte-exact, versioned, no hand-maintained duplicate structs |
| RNG / determinism | `rand` + `rand_chacha` seeded streams | Every crash replayable from its seed alone |
| Observability | `tracing` + `tracing-subscriber` (JSON) | Structured logs that the report layer can parse |
| Reports | `serde_json` + `askama` HTML templates | Machine-readable for CI, readable for humans |
| Testing | `cargo test` + `insta` snapshots | Golden-packet snapshots catch codec regressions |

## Repository structure
```text
minecraft-protocol-fuzzer/
├── Cargo.toml
├── build.rs                    # codegen from protocol-spec/ → src/spec/packets.rs
├── protocol-spec/
│   ├── 1.21.4.toml             # states, packet IDs, field layouts
│   └── 1.20.6.toml
├── profiles/
│   ├── paper.toml
│   ├── velocity.toml
│   └── vanilla.toml
├── src/
│   ├── main.rs                 # CLI: fuzz / replay / minimize / report
│   ├── spec/                   # generated structs + StateMachine
│   ├── codec/                  # VarInt, string, NBT, compression
│   ├── mutate/
│   │   ├── engine.rs           # scheduler + seed handling
│   │   ├── strategies.rs       # bitflip, truncate, len-negate, depth-bomb…
│   │   └── corpus.rs           # add / load / minimize
│   ├── transport.rs            # tokio TcpClient, handshake + login sequence
│   ├── observe/
│   │   ├── crash.rs            # log signature + reset detection
│   │   └── desync.rs           # teleport confirm + inventory echo
│   ├── minimize.rs             # delta-debugging shrinker
│   └── report/
│       ├── json.rs
│       ├── dedupe.rs           # stack-trace hashing
│       └── templates/finding.html
├── corpus/regressions/         # committed known-bad inputs
├── fuzz.toml                   # workers, seed, target profile, run budget
├── scripts/
│   └── triage.sh               # nightly findings → issue tracker
├── docs/
│   ├── mutation-strategies.md
│   └── crash-triage.md
└── tests/
    ├── replay.rs
    └── golden_packets.rs
```

## Milestones
- [ ] Week 1: Spec parser + codegen for 1.21.4; raw TCP client completes handshake → login → play against a local Paper server with byte-exact packets
- [ ] Week 2: Mutation engine with seeded RNG, corpus store, crash detection via server log scraping and connection-reset signals
- [ ] Week 3: State-machine-aware scheduling, compression + NBT edge strategies, tokio parallel workers with per-worker seeds
- [ ] Week 4: Desync detection (teleport confirm, inventory echo), delta-debugging minimizer, one-command repro emission
- [ ] Week 5: Report generation with stack-hash dedupe, severity rating, regression replay mode, CI exit codes
- [ ] Week 6: 24-hour fuzz runs against Paper + Velocity + two production plugin sets, triage findings, write-up and demo video

## Benchmarks & metrics
| Metric | Target | How to measure |
|---|---|---|
| Mutation throughput | ≥ 20k packets/sec per core | internal counter reported via `tracing` every 10s |
| Unique crash signatures | ≥ 5 in a 24h run on unmodified Paper + plugins | stack-hash dedupe count in the findings store |
| Time to first crash (seeded bug) | < 10 minutes | injected panic in a test plugin, wall-clock timer |
| False-positive rate | < 5% | manual triage of 100 randomly sampled reports |
| Corpus reproducibility | 100% of minimized cases replay | `cargo test --test replay` pass rate |
| State / packet coverage | all 5 states, ≥ 90% of packet types sent | coverage counter in the spec layer |

## Demo & write-up plan
- Beat 1: launch a live run — show throughput, state coverage, and corpus size climbing in real time
- Beat 2: the target Paper server dies; the fuzzer auto-generates a report with stack hash, minimized repro, and one-command replay
- Beat 3: fix the buggy plugin handler, rerun regression replay, show the corpus passing green
- Beat 4: CI demo — a PR gets gated by the fuzzer artifact, then a 24h scheduled run's dashboard
- Suggested blog post title: *Fuzzing Minecraft's Wire Protocol: Finding 5 Paper Crashes Before Your Players Do*

## Hiring pitch
> I built a spec-driven protocol fuzzer that found real crashes in a stock Paper + plugin stack in under an hour — the same class of bug that takes big servers down mid-raid. It speaks the wire protocol byte-exactly, minimizes every crash to a one-command repro, and runs as a regression gate in CI. If your network needs someone who treats packet validation and uptime as a product feature, I'd love to show you the reports.
