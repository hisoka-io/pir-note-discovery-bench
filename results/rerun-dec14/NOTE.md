# Note on `query_up_bytes_by_handle`

The JSONs in this directory were written by an earlier harness that sized the by-handle query as the first query
with the packing keys removed and no session handle set: 15,483 B. A real by-handle query carries an 8-byte handle,
15,491 B, which the current harness records (`src/inspire_arm.rs`, pinned by `one_shard_wire_bytes`) and which
`results/repeat-loaded-dec14/` shows. Every other field here is as measured.
