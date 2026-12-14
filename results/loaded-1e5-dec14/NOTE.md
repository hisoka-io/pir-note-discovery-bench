# Note on these runs

Three 10^5-record cells (simplepir, inspire-shard, inspire-fanout; 736 B records, 3 queries, 8 threads) from the
earlier of the two runs of these cells on 2026-12-14 (equivalent to `bash scripts/run.sh <scheme> 100000`). Each JSON
is the program output exactly as printed. RESULTS.md section 3 tabulates the later run of the same cells
(`results/measured/`); the sentence after that table cites this one.

The harness of this run did not record the load average (the `loadavg_start` and `loadavg_end` fields came later), so
these JSONs carry no load figure.

Respond medians (MEASURED, the middle of the three per-query values in each JSON): simplepir 0.0073 s, inspire-shard
0.4233 s, inspire-fanout 19.39 s.

`query_up_bytes_by_handle` in the inspire-shard and inspire-fanout JSONs reads 15,483 B: an earlier harness sized the
by-handle query as the first query with the packing keys removed and no session handle set. A real by-handle query
carries an 8-byte handle, 15,491 B, which the current harness records (`src/inspire_arm.rs`, pinned by
`one_shard_wire_bytes`) and which `results/repeat-loaded-dec14/` shows. Every other field here is as measured.
