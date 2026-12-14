# Reproduce

Requirements: Rust 1.89 or newer (measured with rustc 1.98.1), Python 3 for the summary table, Linux for the
`/proc/self/status` peak-memory reading, network access for cargo to fetch the two pinned git dependencies.

## Build and test

```bash
git clone <this repository> pir-note-discovery-bench && cd pir-note-discovery-bench
cargo test --release
```

Expect `test result: ok. 8 passed`. What each test can catch:

- `query_secret_is_not_replayable_from_public_seed` fails if the SimplePIR client draws its secret from a stream keyed
  by the public matrix seed (replace `client_rng()` in `make_query` with `ChaCha20Rng::from_seed(*a_seed)` to see it
  go red: "server recovered 4 of 4 queried columns").
- `published_layout_bytes` pins the SimplePIR hint, query and response bytes at 10^5 and 10^6 records, and
  `small_database_round_trip` checks that the bytes the run reports are the sizes of the real hint, query and
  response objects. Dropping the `* 4` from `Layout::hint_bytes` turns both red.
- `one_shard_wire_bytes` and `two_shard_fanout_round_trip` pin the InsPIRe CRS (1,017,542 B), the first and
  by-handle query (61,735 and 15,491 B) and the per-shard response, unswitched (19,278 B) and switched to the 36-bit
  modulus (11,598 B), and check that a two-shard fanout downloads both shards. Counting only the target shard's
  response turns the fanout test red. Both tests also decode the record from the switched response.

## Cells behind RESULTS.md

Each cell: `bash scripts/run.sh <scheme> <records> [record_bytes=736] [queries=3] [threads=8]`. It writes
`runs/<scheme>-<records>-<record_bytes>-t<threads>.json`. The published runs are copied in `results/measured/`.

```bash
for n in 100000 300000 1000000 3000000; do bash scripts/run.sh simplepir $n; done
for n in 100000 300000 1000000; do
  bash scripts/run.sh inspire-fanout $n
  bash scripts/run.sh inspire-fanout-pre $n
done
bash scripts/run.sh inspire-shard 100000
bash scripts/run.sh inspire-shard-pre 100000
bash scripts/run.sh inspire-fanout 2000000 736 1   # one query; peak RSS 10,043 MiB under the 10 GiB cap
python3 scripts/summarize.py runs
```

The low-load reruns in `results/rerun-dec14/` (with the switched-response fields) are:

```bash
bash scripts/run.sh inspire-shard-pre 100000
bash scripts/run.sh inspire-fanout-pre 100000
bash scripts/run.sh simplepir 1000000
bash scripts/run.sh inspire-fanout-pre 1000000
bash scripts/run.sh inspire-fanout 1000000
```

The loaded repeats in `results/repeat-loaded-dec14/` (RESULTS.md section 7) are the `inspire-shard-pre 100000`,
`simplepir 1000000` and `inspire-fanout-pre 1000000` commands above, run with the current harness; they record
`query_up_bytes_by_handle` as 15,491.

The other two saved sets come from the same commands run with the earlier harness, which recorded
`query_up_bytes_by_handle` as 15,483 (`NOTE.md` in each):
`results/loaded-1e5-dec14/` (`simplepir`, `inspire-shard` and `inspire-fanout` at 100000, RESULTS.md section 3) and
`results/repeat-fresh-dec14/` (`simplepir 1000000` and `inspire-fanout-pre 1000000 736 1`, one query; RESULTS.md
section 7). `python3 scripts/summarize.py results/<directory>` regenerates each `summary.md`.

Peak memory per cell is in RESULTS.md section 3; the largest cells need 8 to 10 GiB. Wall time on a 16-core machine
(`wall_s` in each JSON, after the build, at the recorded load): under 2 minutes for every cell except `simplepir` at
3 x 10^6 (228 s), `inspire-fanout` at 3 x 10^5 (244 s), 10^6 (278 s at load 2.3, 918 s at load 29.8) and 2 x 10^6
(575 s for 1 query), and `inspire-fanout-pre` at 10^6 (164 s at load 7.5, 304 s for 1 query at load 32.7, 403 s at
load 47.9, 460 s at load 26.5).

## The memory-cap boundaries

Every published run was started inside a cgroup capped at 10 GiB with swap off:

```bash
systemd-run --user --scope -p MemoryMax=10G -p MemorySwapMax=0 -- bash scripts/run.sh simplepir 4000000 736 1
```

The cells `simplepir 4000000`, `simplepir 10000000`, `inspire-fanout-pre 1500000` and `inspire-fanout 3000000`
end with the scope's `oom-kill` result (`journalctl --user | grep oom`), which is how RESULTS.md section 4 records
them. The same event shows twice: the run exits with code 143 (128 + 15, SIGTERM) when systemd stops the scope, and
the journal line `Failed with result 'oom-kill'` gives the reason. Both are quoted in
`results/caps/cap-boundaries.md`.

## Derived sizes for any N

```bash
cargo run --release -- plan --n 10000000 --record 736
```

prints the SimplePIR layout (L, M, p, hint, query and response bytes, server words) and the InsPIRe shard count and
column memory. `results/plan-*.json` hold the outputs used in RESULTS.md section 5.
