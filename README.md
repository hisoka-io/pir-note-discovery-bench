# pir-note-discovery-bench

One harness, one synthetic database of 736-byte note records, two single-server PIR schemes on the same machine with
the same thread count: SimplePIR (through `raven-isimplepir`) and InsPIRe (through `raven-inspire`). It reports what a
wallet pays to fetch one of its notes privately: bytes up, bytes down, the one-time hint, server time, client time and
server memory, at 10^5 to 10^7 notes.

**Answer at 10^6 notes (MEASURED, 8 threads):** SimplePIR costs a 104.6 MB hint once per database version, then
102.6 KB up and 102.2 KB down per note, with 0.045 s of server time in a low-load run. The InsPIRe library needs no
database-dependent hint; its client is built from a 1.02 MB public CRS (1,017,542 B, once per parameter set, the same
at every N). Its first query sends 61.7 KB with the client's packing keys inline and each later query 15.5 KB by
session handle. It answers one shard of 2,048 records per query, so to keep the query private over all 10^6 notes
the server answers every shard: 9.43 MB down as served by the library's unswitched response, or 5.67 MB with the
library's 36-bit mod-switched response, and 32.7 s of server time with its packing precompute.
At 10^7 notes the byte counts follow from the parameters (DERIVED): a 352.7 MB SimplePIR hint and 0.69 MB per query,
against 56.6 MB (switched) to 94.1 MB (unswitched) down per InsPIRe-library query; both servers exceed a 10 GiB
memory cap there, so 10^7 times are ESTIMATE. Bytes are exact in every run; times on this shared 16-core machine
spread by up to 4.1x between runs of one cell.

**Status:** experimental. Two arms measured; a full-database InsPIRe arm, YPIR, a modelled EpochPIR
row, the discovery access pattern and a SimplePIR server that fits 10^7 notes are the next milestones.

## Run it

```bash
cargo test --release                                   # 8 tests, about 10 s
bash scripts/run.sh simplepir 100000                   # one cell, writes runs/simplepir-100000-736-t8.json
python3 scripts/summarize.py runs                      # table of every cell in runs/
```

REPRODUCE.md lists every cell behind the tables and how each one was capped.

## Headline numbers (N = 10^6 records of 736 B)

| Arm | One-time download | Query up | Response down | Server per query | Server process peak RSS | Tag |
|---|---:|---:|---:|---:|---:|---|
| SimplePIR | 104,632,320 B hint | 102,568 B | 102,180 B | 0.045 s | 2,802 MiB | MEASURED |
| InsPIRe library, all shards, packing precompute | 1,017,542 B CRS | 61,735 B first, 15,491 B later | 9,426,942 B unswitched; 5,671,422 B switched to 36 bits | 32.7 s | 8,616 MiB | MEASURED |
| InsPIRe library, all shards | 1,017,542 B CRS | 61,735 B first, 15,491 B later | 9,426,942 B unswitched; 5,671,422 B switched | 91.0 s | 5,133 MiB | MEASURED |
| InsPIRe library, one shard (privacy set 2,048) | 1,017,542 B CRS | 61,735 B first, 15,491 B later | 19,278 B unswitched; 11,598 B switched | 0.046 s (one shard, with precompute, measured at 10^5) | n/a | MEASURED |

Times are from the reruns of 2026-12-14 07:43Z to 07:56Z at a 1-minute load average of 2.3 to 7.5 on 16 cores
(`results/rerun-dec14/`). Runs of the same cells at load 13.7 to 47.9 gave 0.055 to 0.081 s, 88.9 to 112.4 s,
304.9 s and 0.116 to 0.187 s (RESULTS.md sections 3 and 7; `results/measured/`, `results/repeat-fresh-dec14/` and
`results/repeat-loaded-dec14/`): times on this shared machine spread by up to 4.1x between runs of one cell. Bytes
are exact and the same in every run. The server time is the unswitched respond loop; the 36-bit switch of every
shard's response adds 0.021 s at 10^6 and runs outside it. RESULTS.md has every cell, the memory-cap boundaries, the
10^7 rows and cross-checks against the SimplePIR and EpochPIR papers.

## What it builds on

- SimplePIR, Henzinger, Hong, Corrigan-Gibbs, Meiklejohn and Vaikuntanathan (ePrint 2022/949), through
  [hisoka-io/iSimplePIR](https://github.com/hisoka-io/iSimplePIR) (MIT), a Rust port of their Go reference.
- InsPIRe, Mahdavi, Patel, Seo and Yeo (ePrint 2025/1352), through
  [hisoka-io/inspire-rs](https://github.com/hisoka-io/inspire-rs) (Apache-2.0), a fork of igor53627's inspire-rs.
- Nethermind's [oob-private-transfers](https://github.com/NethermindEth/oob-private-transfers) (Apache-2.0): the
  736-byte record and the client-secret rule that the regression test in `src/simplepir_arm.rs` enforces.
- EpochPIR and ReinsPIRe by the InsPIRe authors (ePrint 2026/3025, 2026/1934), cited for their published figures.

SOURCES.md lists every source and what was taken from it; NOTICE carries the credits.

## Licence

MIT OR Apache-2.0, at your option. The two PIR libraries are fetched by cargo at pinned commits under their own
licences (MIT, Apache-2.0).
