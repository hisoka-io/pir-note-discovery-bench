# Note on this repeat

Two 10^6-record cells run from a fresh clone of this repository built in its own target directory (RESULTS.md section 7,
column "Repeat 05:30Z"), equivalent to `bash scripts/run.sh simplepir 1000000` (3 queries) and
`bash scripts/run.sh inspire-fanout-pre 1000000 736 1` (one query, so its respond median is that single value). Each
JSON is the program output exactly as printed.

Load average at run start and end (1-minute value from `loadavg_start` and `loadavg_end`; MEASURED): simplepir 36.15 and
32.65, inspire-fanout-pre 32.65 and 63.07. Respond medians: simplepir 0.0763 s, inspire-fanout-pre 112.4 s. Peak RSS
2,801 and 8,622 MiB (`summary.md` rounds down). `wall_s`: 107.2 s and 304.2 s.

Bytes match `results/rerun-dec14/` and `results/repeat-loaded-dec14/`: hint 104,632,320 B, query 102,568 B and response
102,180 B for simplepir; CRS 1,017,542 B, first query 61,735 B and response 9,426,942 B for inspire-fanout-pre.

`query_up_bytes_by_handle` in the inspire-fanout-pre JSON reads 15,483 B: an earlier harness sized the by-handle query
as the first query with the packing keys removed and no session handle set. A real by-handle query carries an 8-byte
handle, 15,491 B, which the current harness records (`src/inspire_arm.rs`, pinned by `one_shard_wire_bytes`) and which
`results/repeat-loaded-dec14/` shows. This run predates the switched-response fields, so none is recorded here. Every
other field here is as measured.
