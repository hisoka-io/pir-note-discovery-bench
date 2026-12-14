# Results

Tags: **MEASURED** (run here; command in REPRODUCE.md, JSON in `results/measured/`), **DERIVED** (arithmetic on
measured or parameter values, formula shown), **READ** (cited source, link and date), **INFERRED** (reasoning),
**ESTIMATE** (extrapolated beyond what fits the 10 GiB per-run memory cap).

Setup for every MEASURED row: one machine (16 cores, x86-64, WSL2 Linux 6.18), `RAYON_NUM_THREADS=8` for both
schemes, records of 736 bytes (the encrypted note record size used by Nethermind's out-of-band design), each run
inside a cgroup capped at 10 GiB of memory with swap off. "Peak RSS" is the whole process (`VmHWM`), so it also
covers building the database and the client's state. Each row retrieves 3 records (1 for probes) by known index
and checks every retrieved byte against the generator: 3 of 3 correct in every MEASURED row. Times are the median of
the queries. The machine was shared with other jobs, so every JSON records the 1-minute load average at run start
(the `load start` column, on 16 cores). Section 2 holds the low-load reruns (load 2.3 to 7.5); sections 3 and 7 hold
runs at load 13.7 to 60, which are loaded-machine times. Between runs of one cell the respond time moved by up to
4.1x (section 7), so a single time is one sample of a spread. Byte counts are exact and the same in every run.

## 1. What each arm is

| Arm | Library | Privacy set per query | One-time download | What the server does per query |
|---|---|---|---|---|
| `simplepir` | raven-isimplepir `65d1475` (Rust port of the SimplePIR reference) | all N records | hint `H = D * A`, once per database version | one pass over the matrix: `L x M` 32-bit multiply-adds |
| `inspire-fanout` | raven-inspire `2cc8f31`, `InspireParams::d2048`, InspiRING packing | all N records | no database-dependent hint; the 1,017,542 B public CRS once per parameter set, the same at every N (the harness builds the client from it; the client then builds its own packing keys) | the same encrypted query answered on every shard of 2,048 records; every shard's response is downloaded |
| `inspire-fanout-pre` | as above, plus `ShardData::precompute_packing` on every shard | all N records | the same CRS | as above; the server folds the first packing step per shard ahead of queries into a store as large as the shard's columns (1.68x the whole process's peak RSS at 10^6: 8,625 against 5,132 MiB) |
| `inspire-shard`, `-pre` | as above | 2,048 records (one shard, named in the query) | the same CRS | one shard |

The library's query names its target shard in the clear (READ, raven-inspire `src/pir/query.rs`, the `shard_id`
field of `ClientQuery`), so a query private over all N records needs the fanout. The fanout arm measures this
library run over every shard. It is a different construction from the paper's full-database InsPIRe, which
performs a second level of PIR by homomorphic polynomial evaluation (READ, ePrint 2025/1352 abstract); a
full-database InsPIRe arm is the next milestone of this bench.

Response form. The timed respond loop serves the library's unswitched response (`ServerResponse::to_binary`), which
is the `response down B` column. The library also offers a response mod-switched to a 36-bit modulus behind its
`mod-switch-response` feature (READ, raven-inspire README, "Response, mod-switched to a 36-bit modulus"). Since the
2026-12-14 reruns every InsPIRe row also switches every shard's response with `mod_switch_response_checked` after
the timed loop, records the switched bytes (`switched 36-bit down B`) and decodes the target record from the
switched wire bytes with `extract_inspiring_mod_switched`: 3 of 3 correct in every rerun. A 1,024 B cell switches
from 19,278 to 11,598 B per shard (MEASURED, 0.60x).

Timing scope. The InsPIRe `server_respond_s` loop also clones the expanded query for each shard and serializes each
response. The reruns time the library's respond call alone as `server_respond_core_s`: at 10^6 with the precompute it
is 32.63 s of 32.66 s (median query), so the clone and serialization are under 0.1% (MEASURED). The 36-bit switch of
all 489 responses takes 0.021 s (`server_switch36_s`).

## 2. Headline table, N = 10^6 records of 736 B (MEASURED)

Low-load reruns of 2026-12-14 07:43Z to 07:56Z (`results/rerun-dec14/`, 1-minute load 2.3 to 7.5 at start):

| Arm | One-time download | Query up | Response down (unswitched / switched 36-bit) | Server per query | Client query / decode | Server process peak RSS |
|---|---:|---:|---:|---:|---:|---:|
| simplepir | 104,632,320 B hint | 102,568 B | 102,180 B | 0.045 s | 0.033 s / 0.0001 s | 2,802 MiB |
| inspire-fanout-pre | 1,017,542 B CRS | 61,735 B first query (keys inline), 15,491 B later by handle | 9,426,942 / 5,671,422 B | 32.7 s | 0.0015 s / 0.0001 s | 8,616 MiB |
| inspire-fanout | 1,017,542 B CRS | 61,735 / 15,491 B | 9,426,942 / 5,671,422 B | 91.0 s | 0.0014 s / 0.0001 s | 5,133 MiB |

The loaded runs of section 3 (load 23 to 48) gave 0.081 s, 88.9 s and 304.9 s for the same three cells, with
identical bytes and peak RSS within 0.2%; section 7 lists the repeats. The packing keys are 46,252 B of the first
query. A later query replaces them with an 8-byte session handle: 15,491 B, serialized from the same query with the
keys removed and a handle set (MEASURED, pinned by test; the library README gives the same 15,491 B). The
`query_up_bytes_by_handle` field reads 15,491 in `results/repeat-loaded-dec14/`; the JSONs in `results/measured/`
and `results/rerun-dec14/` were written by an earlier harness that counted the first query minus the keys without
the handle, 15,483 B (a `NOTE.md` in each of those directories says so). After the first query, SimplePIR sends
102,568 B per query against InsPIRe's 15,491 B.

Server setup at this size: simplepir 54.4 s (hint computation; 68.8 s in the loaded run), inspire 3.6 to 4.6 s plus
60.7 s for the packing precompute (119.6 s in the loaded run) (MEASURED).

## 3. All measured cells

Generated by `python3 scripts/summarize.py results/measured` (MEASURED, first runs at load 17 to 60; these JSONs
predate the switched-response fields, so that column reads n/a here and is filled in `results/rerun-dec14/`):

| scheme | N | record B | privacy set | hint B | CRS B | query up B | response down B | switched 36-bit down B | setup s | precompute s | respond s (median) | client query s | client decode s | peak RSS MiB | load start |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| inspire-fanout | 100,000 | 736 | 100,000 | 0 | 1,017,542 | 61,735 | 944,622 | n/a | 1.33 | 0.00 | 20.0850 | 0.0021 | 0.0002 | 1,138 | 39.62 |
| inspire-fanout | 300,000 | 736 | 300,000 | 0 | 1,017,542 | 61,735 | 2,833,866 | n/a | 2.52 | 0.00 | 81.1526 | 0.0021 | 0.0002 | 1,937 | 42.13 |
| inspire-fanout | 1,000,000 | 736 | 1,000,000 | 0 | 1,017,542 | 61,735 | 9,426,942 | n/a | 6.11 | 0.00 | 304.9243 | 0.0025 | 0.0002 | 5,132 | 29.75 |
| inspire-fanout | 2,000,000 | 736 | 2,000,000 | 0 | 1,017,542 | 61,735 | 18,834,606 | n/a | 17.29 | 0.00 | 553.4013 | 0.0018 | 0.0002 | 10,043 | 59.40 |
| inspire-fanout-pre | 100,000 | 736 | 100,000 | 0 | 1,017,542 | 61,735 | 944,622 | n/a | 1.19 | 15.49 | 3.5350 | 0.0018 | 0.0001 | 1,505 | 45.98 |
| inspire-fanout-pre | 300,000 | 736 | 300,000 | 0 | 1,017,542 | 61,735 | 2,833,866 | n/a | 2.53 | 47.85 | 13.4936 | 0.0022 | 0.0002 | 3,102 | 16.86 |
| inspire-fanout-pre | 1,000,000 | 736 | 1,000,000 | 0 | 1,017,542 | 61,735 | 9,426,942 | n/a | 4.31 | 119.63 | 88.9371 | 0.0020 | 0.0002 | 8,625 | 47.85 |
| inspire-shard | 100,000 | 736 | 2,048 | 0 | 1,017,542 | 61,735 | 19,278 | n/a | 1.17 | 0.00 | 0.5000 | 0.0022 | 0.0002 | 1,132 | 40.11 |
| inspire-shard-pre | 100,000 | 736 | 2,048 | 0 | 1,017,542 | 61,735 | 19,278 | n/a | 1.43 | 15.42 | 0.1161 | 0.0021 | 0.0002 | 1,491 | 45.65 |
| simplepir | 100,000 | 736 | 100,000 | 32,194,560 | n/a | 33,336 | 31,440 | n/a | 14.40 | 0.00 | 0.0249 | 0.0512 | 0.0001 | 348 | 39.12 |
| simplepir | 300,000 | 736 | 300,000 | 56,340,480 | n/a | 57,144 | 55,020 | n/a | 23.28 | 0.00 | 0.0162 | 0.0196 | 0.0001 | 918 | 24.81 |
| simplepir | 1,000,000 | 736 | 1,000,000 | 104,632,320 | n/a | 102,568 | 102,180 | n/a | 68.81 | 0.00 | 0.0810 | 0.0608 | 0.0002 | 2,802 | 23.24 |
| simplepir | 3,000,000 | 736 | 3,000,000 | 182,435,840 | n/a | 176,472 | 178,160 | n/a | 221.60 | 0.00 | 0.1627 | 0.0668 | 0.0003 | 8,017 | 23.23 |

The three 10^5 rows without the precompute were run twice; the table holds the second run (with load recorded).
The earlier run (`results/loaded-1e5-dec14/`, from a harness that did not record load) gave respond medians of
0.0073 s (simplepir), 0.4233 s (inspire-shard) and 19.39 s (inspire-fanout). The spread between two runs of one cell
on this loaded machine reaches 3.4x for the shortest timings (0.0249 s against 0.0073 s), and 4.1x with the repeats
of section 7.

## 4. Where each arm hits the 10 GiB cap (MEASURED)

| Arm | Largest N that ran | First N refused by the cap | Evidence |
|---|---:|---:|---|
| simplepir (32-bit database words) | 3,000,000 (8,017 MiB) | 4,000,000 and 10,000,000 (oom-kill inside the capped scope) | `results/caps/cap-boundaries.md` (journal lines `Failed with result 'oom-kill'`); 4,000,000 repeated from a fresh clone |
| inspire-fanout-pre | 1,000,000 (8,625 MiB) | 1,500,000 (oom-kill) | same file |
| inspire-fanout | 2,000,000 (10,043 MiB, 1 query) | 3,000,000 (oom-kill) | same file |

Why (DERIVED from `pirbench plan`, `results/plan-*.json`): the SimplePIR server holds `L * M` 32-bit words, one per
9-bit (or 8-bit) element: 7,860,062,880 B at 3 x 10^6 records and 29,440,315,008 B at 10^7. The InsPIRe server holds
`shards * 512 columns * 2048 coefficients * 8 B`: 4,102,029,312 B at 10^6 and 40,961,572,864 B at 10^7, and the
packing precompute adds a store of the same size (READ, raven-inspire README, "The store is as large as the shard's
columns").

## 5. 10^7 records: derived sizes and estimated times

Byte counts follow from the parameters alone (DERIVED, `pirbench plan --n 10000000`): exact, not estimates.

| Quantity at N = 10^7, 736 B | simplepir | inspire-fanout |
|---|---:|---:|
| Parameters | L = 86,112, M = 85,471, p = 495, 8 bits per element | 4,883 shards of 2,048, 1,024 B cells |
| One-time download | 352,714,752 B hint | 1,017,542 B CRS (MEASURED: independent of N) |
| Query up | 341,884 B | 61,735 B (DERIVED: independent of N) |
| Query up, later queries | 341,884 B | 15,491 B by session handle |
| Response down | 344,448 B | 94,134,474 B unswitched, 56,633,034 B switched to 36 bits (DERIVED: 4,883 x 19,278 B and 4,883 x 11,598 B, the per-shard responses MEASURED above) |
| Server database in memory | 29,440,315,008 B as 32-bit words | 40,961,572,864 B of columns |
| Server per query | 0.61 s **ESTIMATE** (0.1627 s x 7.36e9 / 1.965e9 words, linear in `L * M` from the 3 x 10^6 cell, run at load 23) | 909 s **ESTIMATE** (91.0 s / 489 x 4,883, the low-load 10^6 rerun); 326 s with the precompute **ESTIMATE** (32.66 s / 489 x 4,883) |
| Server setup | 830 s **ESTIMATE** (hint cost linear in `L * M * n`; 221.6 s x 7.36e9 / 1.965e9, run at load 23) | 36 s **ESTIMATE** (linear in shards: 3.65 s x 4,883 / 489) plus 607 s precompute **ESTIMATE** (60.75 s x 4,883 / 489) |

The SimplePIR 10^7 times scale a cell run at load 23 and carry that load; the 10^6 SimplePIR cell ran 1.8x faster
at load 4.4 (0.045 s against 0.081 s). The InsPIRe 10^7 times scale the low-load 10^6 reruns; the same formulas on
the loaded 10^6 runs of section 3 give 3,045 s, 888 s, 43 s and 1,195 s (DERIVED), which shows how far load moves
these estimates.

INFERRED: a SimplePIR server that stores one 8-bit element per byte holds 7.36 GB at 10^7 and would fit under the cap;
that storage layout is the next milestone of the SimplePIR arm, so the 10^7 row can move from ESTIMATE to MEASURED.

## 6. Cross-checks against published figures

- SimplePIR paper abstract (READ, ePrint 2022/949, and the USENIX Security 2023 presentation page
  https://www.usenix.org/conference/usenixsecurity23/presentation/henzinger, re-read 2026-12-14 07:57Z and 13:35Z): a
  1 GB database gives a 121 MB hint and 242 KB of communication per query. Here, 736 MB of records gives a 104.6 MB
  hint and 204.7 KB per query (DERIVED: 102,568 + 102,180 B), in line with the square-root scaling of both
  quantities (sqrt(736/1000) x 121 MB = 103.8 MB).
- SimplePIR server throughput: 736 MB of records answered in 0.045 s with 8 threads at load 4.4 is 16.4 GB/s
  aggregate, 2.0 GB/s per thread (DERIVED; 9.1 GB/s at load 23 in the first run). The paper reports 10 GB/s per core
  (READ, same abstract); this implementation stores each 9-bit element in a 32-bit word, so it reads 2.62 GB per
  query (DERIVED), 58 GB/s.
- EpochPIR (READ, ePrint 2026/3025 abstract, read 2026-12-14 04:52Z and re-read 13:35Z with the same figures):
  256 B entries, 8 GB database, 74 KB per query at 10.7 GB/s single-core throughput without a client hint; a
  communication-optimised variant at 26 KB per query. A modelled EpochPIR row built from these figures is the next
  milestone of this bench; the search of 2026-12-14 located no public implementation to measure.

## 7. Repeats of the headline cells (MEASURED)

Each repeat ran from a fresh clone of this repository built in its own target directory (`results/repeat-fresh-dec14/`
for 05:30Z, `results/repeat-loaded-dec14/` for 13:14Z). Respond medians, with the 1-minute load at run start; the
05:30Z inspire-fanout-pre run timed one query:

| Cell | Section 2 rerun | Section 3 run | Repeat 05:30Z | Repeat 13:14Z |
|---|---:|---:|---:|---:|
| simplepir 10^6 | 0.045 s (load 4.4) | 0.081 s (23.2) | 0.076 s (36.2) | 0.055 s (22.6) |
| inspire-fanout-pre 10^6 | 32.7 s (7.5) | 88.9 s (47.9) | 112.4 s (32.7) | 90.6 s (26.5) |
| inspire-shard-pre 10^5 | 0.046 s (3.9) | 0.116 s (45.7) | not repeated | 0.187 s (13.7) |

Every byte count matched exactly in every repeat: hint, query and response in both; CRS, first and by-handle query
and the switched 36-bit response in the 13:14Z repeat, which records them. Peak RSS stayed within 0.6% (2,801 to
2,802 MiB, 8,616 to 8,631 MiB, 1,483 to 1,491 MiB). `pirbench plan` printed files identical to `results/plan-*.json`:
10^7 in both repeats, and 10^5, 3 x 10^5, 10^6 and 3 x 10^6 as well at 13:14Z. Times on this shared machine spread by
up to 4.1x for one cell (inspire-shard-pre, 0.187 s against 0.046 s), and they do not order by load alone (0.116 s at
load 45.7, 0.187 s at load 13.7). A repeat of the time rows on an idle machine is the next step for this table.

## 8. Coverage

- Arms measured: 2 of the 3 planned (SimplePIR, InsPIRe library); YPIR is the next arm.
- Sizes: 10^5, 3 x 10^5, 10^6 for both arms, 3 x 10^6 for SimplePIR, 2 x 10^6 for the InsPIRe fanout: MEASURED.
  10^7: DERIVED bytes and ESTIMATE times.
- Access pattern: retrieval by known index. The discovery pattern (scanning a tag index first) and incremental hint
  updates for an append-only note set follow next.
- Tests: 8 of 8 pass (`cargo test --release`). Four of them pin the published byte counts (SimplePIR hint, query and
  response at 10^5 and 10^6; InsPIRe CRS, first and by-handle query, per-shard response unswitched and switched, and
  the two-shard fanout total); each was shown able to fail: dropping the hint's `* 4`, counting only the target
  shard's unswitched response, counting only the target shard's switched response, and leaving the handle out of the
  by-handle query each turned a test red, and the restored sources (checked by sha256) gave 8 of 8 green. The set also
  includes a regression test that a SimplePIR server holding the public matrix seed cannot rebuild the client's
  secret. It was shown able to fail: with the client stream keyed from the public seed the server recovered 4 of 4
  queried columns and the test went red; restored by sha256, green.
