//! InsPIRe arm over `raven-inspire` (a fork of igor53627/inspire-rs, Apache-2.0), InspiRING packing at d = 2048.
//!
//! The library answers a query against one shard of `ring_dim` records named in the query. A query that is
//! private over all N records has to be answered on every shard, so this arm reports two rows:
//! `shard` (the per-shard unit: privacy set of `ring_dim` records) and `fanout` (the same encrypted query
//! answered on every shard and every response downloaded: privacy set N).
//! Every response is also mod-switched to the library's served 36-bit modulus outside the timed respond loop,
//! so each row carries both the unswitched and the switched download, and the target shard is decoded from both.

use std::time::Instant;

use raven_inspire::math::GaussianSampler;
use raven_inspire::params::InspireParams;
use raven_inspire::pir::mod_switch::{
    extract_inspiring_mod_switched, mod_switch_response_checked, MOD_SWITCH_TARGET_36BIT,
};
use raven_inspire::pir::{
    extract_inspiring, respond_inspiring_cached, setup, ClientSession, ServerInspiringCache,
    ServerResponse, ServerSessionHandle,
};
use serde_json::{json, Value};

use crate::notes;

/// Smallest legal InsPIRe record width that holds `rec_bytes`: 2w bytes with w a power of two.
pub fn cell_bytes(rec_bytes: usize, ring_dim: usize) -> Result<usize, String> {
    let w = rec_bytes.div_ceil(2).next_power_of_two();
    if w > ring_dim / 2 {
        return Err(format!("record of {rec_bytes} B exceeds the widest InsPIRe cell at d={ring_dim}"));
    }
    Ok(2 * w)
}

pub fn run(
    n_records: u64,
    rec_bytes: usize,
    n_queries: usize,
    fanout: bool,
    precompute: bool,
) -> Result<Value, String> {
    let params = InspireParams::d2048();
    let d = params.ring_dim;
    let cell = cell_bytes(rec_bytes, d)?;
    let n = usize::try_from(n_records).map_err(|e| e.to_string())?;

    let t = Instant::now();
    let mut database = vec![0u8; n * cell];
    for (k, slot) in database.chunks_mut(cell).enumerate() {
        for (j, b) in slot.iter_mut().take(rec_bytes).enumerate() {
            *b = notes::byte(k as u64, j);
        }
    }
    let build_s = t.elapsed().as_secs_f64();

    let t = Instant::now();
    let mut sampler = GaussianSampler::from_os_entropy(params.sigma).map_err(|e| e.to_string())?;
    let (crs, mut encoded, server_secret) =
        setup(&params, &database, cell, &mut sampler).map_err(|e| e.to_string())?;
    drop(server_secret);
    drop(database);
    let cache = ServerInspiringCache::new(&crs, &encoded).map_err(|e| e.to_string())?;
    let setup_s = t.elapsed().as_secs_f64();
    let t = Instant::now();
    if precompute {
        let ctx = params.ntt_context();
        for shard in &mut encoded.shards {
            shard.precompute_packing(cache.pack_params(), &ctx).map_err(|e| e.to_string())?;
        }
    }
    let precompute_s = t.elapsed().as_secs_f64();
    let n_shards = encoded.shards.len();
    let crs_bytes = crs.to_versioned_bytes().map_err(|e| e.to_string())?.len();

    let t = Instant::now();
    let session = ClientSession::with_fresh_secret(crs.clone()).map_err(|e| e.to_string())?;
    let session_s = t.elapsed().as_secs_f64();

    let mut rows = Vec::new();
    let mut key_bytes = 0usize;
    let mut query_inline_bytes = 0usize;
    let mut query_handle_bytes = 0usize;
    for qi in 0..n_queries {
        let k = (qi as u64 * 7_919_993 + 12_345) % n_records;
        let t = Instant::now();
        let (state, seeded) = session.query_seeded_fresh(k, &encoded.config).map_err(|e| e.to_string())?;
        let query_s = t.elapsed().as_secs_f64();
        query_inline_bytes = bincode::serialize(&seeded).map_err(|e| e.to_string())?.len();
        let mut by_handle = seeded.clone();
        by_handle.inspiring_packing_keys = None;
        by_handle.session_handle = Some(ServerSessionHandle(1));
        query_handle_bytes = bincode::serialize(&by_handle).map_err(|e| e.to_string())?.len();
        key_bytes = match &seeded.inspiring_packing_keys {
            Some(keys) => bincode::serialize(keys).map_err(|e| e.to_string())?.len(),
            None => 0,
        };

        let target = seeded.shard_id as usize;
        let expanded = seeded.expand();
        let shards: Vec<usize> = if fanout { (0..n_shards).collect() } else { vec![target] };
        let t = Instant::now();
        let mut down = 0usize;
        let mut core_s = 0.0f64;
        let mut responses = Vec::with_capacity(shards.len());
        for s in shards {
            let mut q = expanded.clone();
            q.shard_id = s as u32;
            let tc = Instant::now();
            let resp = respond_inspiring_cached(&crs, &encoded, &q, &cache).map_err(|e| e.to_string())?;
            core_s += tc.elapsed().as_secs_f64();
            down += resp.to_binary().map_err(|e| e.to_string())?.len();
            responses.push((s, resp));
        }
        let respond_s = t.elapsed().as_secs_f64();

        let t = Instant::now();
        let mut down_switched = 0usize;
        let mut target_resp = None;
        let mut target_switched_wire = None;
        for (s, resp) in responses {
            let switched = mod_switch_response_checked(&params, &resp, MOD_SWITCH_TARGET_36BIT)
                .map_err(|e| e.to_string())?;
            let wire = switched.to_binary().map_err(|e| e.to_string())?;
            down_switched += wire.len();
            if s == target {
                target_resp = Some(resp);
                target_switched_wire = Some(wire);
            }
        }
        let switch_s = t.elapsed().as_secs_f64();
        let resp = target_resp.ok_or("inspire: target shard response missing")?;
        let switched_wire = target_switched_wire.ok_or("inspire: target shard switched response missing")?;

        let t = Instant::now();
        let got = extract_inspiring(&crs, &state, &resp, cell).map_err(|e| e.to_string())?;
        let decode_s = t.elapsed().as_secs_f64();
        let want = notes::record(k, rec_bytes);
        if got[..rec_bytes] != want[..] {
            return Err(format!("inspire: record {k} decoded wrong"));
        }
        let t = Instant::now();
        let served = ServerResponse::from_binary(&switched_wire).map_err(|e| e.to_string())?;
        let got_switched =
            extract_inspiring_mod_switched(&crs, &state, &served, cell).map_err(|e| e.to_string())?;
        let decode_switched_s = t.elapsed().as_secs_f64();
        if got_switched[..rec_bytes] != want[..] {
            return Err(format!("inspire: record {k} decoded wrong from the 36-bit switched response"));
        }
        rows.push(json!({"index": k, "client_query_s": query_s, "server_respond_s": respond_s,
                         "server_respond_core_s": core_s, "server_switch36_s": switch_s,
                         "client_decode_s": decode_s, "client_decode_switched36_s": decode_switched_s,
                         "response_down_bytes": down, "response_down_bytes_switched36": down_switched,
                         "correct": true, "correct_switched36": true}));
    }

    Ok(json!({
        "scheme": format!("{}{}", if fanout { "inspire-fanout" } else { "inspire-shard" }, if precompute { "-pre" } else { "" }),
        "server_packing_precompute": precompute,
        "server_precompute_s": precompute_s,
        "impl": "raven-inspire 2cc8f31, InspireParams::d2048, InspiRING packing; unswitched response timed, 36-bit mod-switched response sized and decoded",
        "n_records": n_records,
        "record_bytes": rec_bytes,
        "cell_bytes": cell,
        "params": {"ring_dim": d, "log2_q": 60, "p": params.p, "sigma": params.sigma},
        "n_shards": n_shards,
        "privacy_set": if fanout { n_records } else { d as u64 },
        "build_db_s": build_s,
        "server_setup_s": setup_s,
        "crs_bytes": crs_bytes,
        "hint_bytes": 0,
        "switch_target_modulus": MOD_SWITCH_TARGET_36BIT,
        "client_session_keygen_s": session_s,
        "packing_key_bytes": key_bytes,
        "query_up_bytes_first": query_inline_bytes,
        "query_up_bytes_by_handle": query_handle_bytes,
        "queries": rows,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_widths() {
        assert_eq!(cell_bytes(736, 2048), Ok(1024));
        assert_eq!(cell_bytes(512, 2048), Ok(512));
        assert_eq!(cell_bytes(32, 2048), Ok(32));
        assert!(cell_bytes(4096, 2048).is_err());
    }

    /// Wire sizes at d = 2048 for a 736 B record (1,024 B cell) do not depend on N; RESULTS quotes them.
    const SHARD_RESPONSE_BYTES: u64 = 19_278;
    const SHARD_RESPONSE_SWITCHED36_BYTES: u64 = 11_598;
    const CRS_BYTES: u64 = 1_017_542;
    const FIRST_QUERY_BYTES: u64 = 61_735;
    const QUERY_BY_HANDLE_BYTES: u64 = 15_491;

    fn assert_fixed_sizes(v: &Value) {
        assert_eq!(v["crs_bytes"], CRS_BYTES);
        assert_eq!(v["query_up_bytes_first"], FIRST_QUERY_BYTES);
        assert_eq!(v["query_up_bytes_by_handle"], QUERY_BY_HANDLE_BYTES);
    }

    #[test]
    fn one_shard_wire_bytes() {
        let v = run(2_048, 736, 1, false, false).expect("run");
        assert_fixed_sizes(&v);
        assert_eq!(v["queries"][0]["response_down_bytes"], SHARD_RESPONSE_BYTES);
        assert_eq!(v["queries"][0]["response_down_bytes_switched36"], SHARD_RESPONSE_SWITCHED36_BYTES);
        assert_eq!(v["queries"][0]["correct_switched36"], true);
    }

    #[test]
    fn two_shard_fanout_round_trip() {
        let v = run(4_096, 736, 1, true, true).expect("run");
        assert_eq!(v["n_shards"], 2);
        assert_eq!(v["queries"][0]["correct"], true);
        assert_eq!(v["queries"][0]["correct_switched36"], true);
        assert_fixed_sizes(&v);
        assert_eq!(v["queries"][0]["response_down_bytes"], 2 * SHARD_RESPONSE_BYTES);
        assert_eq!(v["queries"][0]["response_down_bytes_switched36"], 2 * SHARD_RESPONSE_SWITCHED36_BYTES);
    }
}
