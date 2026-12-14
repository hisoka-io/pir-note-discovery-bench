//! SimplePIR arm over `raven-isimplepir` (a Rust port of the SimplePIR Go reference, MIT).
//!
//! Layout: the database is an `L x M` matrix over Z_p. Each record is cut into `rec_elems` elements of
//! `bits` bits and stored down one column; a column holds `recs_per_col` records. A query selects a column,
//! the response is the whole column (`L` words), and the client decodes only its record's `rec_elems` rows.
//! The client hint is `H = D * A` (`L x n` words), downloaded once per database version.

use std::time::Instant;

use rand_chacha::ChaCha20Rng;
use rand_core::SeedableRng;
use raven_isimplepir::{
    params::{table16_row_for_log_m, CIPHERTEXT_MODULUS_LOG2, LWE_DIM},
    query, respond, setup_owned, ClientHint, ClientQuery, ClientState, LweParams, ServerResponse,
    SEED_BYTES,
};
use rayon::prelude::*;
use serde_json::{json, Value};

use crate::notes;

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub params: LweParams,
    pub rec_bytes: usize,
    pub rec_elems: usize,
    pub recs_per_col: usize,
    pub n_records: u64,
}

impl Layout {
    pub fn new(n_records: u64, rec_bytes: usize) -> Result<Self, String> {
        let mut bits = 9u32;
        for _ in 0..8 {
            let rec_elems = (rec_bytes * 8).div_ceil(bits as usize);
            let recs_per_col = ((n_records as f64 / rec_elems as f64).sqrt().round() as usize).max(1);
            let l = recs_per_col * rec_elems;
            let m = usize::try_from(n_records.div_ceil(recs_per_col as u64)).map_err(|e| e.to_string())?;
            let row = table16_row_for_log_m((m as f64).log2().ceil() as u32);
            let row_bits = 31 - row.p.leading_zeros();
            if row_bits != bits {
                bits = row_bits;
                continue;
            }
            let params = LweParams {
                n: LWE_DIM,
                log2_q: CIPHERTEXT_MODULUS_LOG2,
                p: row.p,
                l,
                m,
                bits_per_element: bits,
            };
            params.validate_production().map_err(|e| e.to_string())?;
            return Ok(Self { params, rec_bytes, rec_elems, recs_per_col, n_records });
        }
        Err(format!("no stable SimplePIR layout for {n_records} records of {rec_bytes} B"))
    }

    /// Client hint `H = D * A`: `L x n` 32-bit words, downloaded once per database version.
    pub fn hint_bytes(&self) -> usize {
        self.params.l * self.params.n * 4
    }

    /// Query: one 32-bit word per column.
    pub fn query_up_bytes(&self) -> usize {
        self.params.m * 4
    }

    /// Response: one 32-bit word per row.
    pub fn response_down_bytes(&self) -> usize {
        self.params.l * 4
    }

    /// (column, first row) of record `k`.
    pub fn locate(&self, k: u64) -> (usize, usize) {
        let col = (k / self.recs_per_col as u64) as usize;
        let blk = (k % self.recs_per_col as u64) as usize;
        (col, blk * self.rec_elems)
    }

    pub fn build_db(&self) -> Vec<u32> {
        let (l, m) = (self.params.l, self.params.m);
        let mut db = vec![0u32; l * m];
        db.par_chunks_mut(m).enumerate().for_each(|(row, cells)| {
            let blk = row / self.rec_elems;
            let e = row % self.rec_elems;
            for (col, cell) in cells.iter_mut().enumerate() {
                let k = (col * self.recs_per_col + blk) as u64;
                if k < self.n_records {
                    *cell = notes::element(k, self.rec_bytes, self.params.bits_per_element, e);
                }
            }
        });
        db
    }
}

/// Client secrets and query noise come from a fresh OS-seeded stream. Never key this stream from the
/// public `A` seed: the server holds that seed, so it could rebuild the secret and read the queried column.
pub fn client_rng() -> ChaCha20Rng {
    ChaCha20Rng::from_os_rng()
}

pub fn make_query(
    layout: &Layout,
    a_seed: &[u8; SEED_BYTES],
    k: u64,
) -> Result<(ClientState, ClientQuery), String> {
    let (col, row0) = layout.locate(k);
    let idx = row0 * layout.params.m + col;
    query(&mut client_rng(), a_seed, &layout.params, idx).map_err(|e| e.to_string())
}

/// Decode record `k`'s rows from a column response: `round((ans[r] - H[r,:] . s) / delta) mod p`.
pub fn decode(
    layout: &Layout,
    hint: &ClientHint,
    state: &ClientState,
    resp: &ServerResponse,
    k: u64,
) -> Vec<u8> {
    let p = &layout.params;
    let (_, row0) = layout.locate(k);
    let delta = p.delta();
    let elems: Vec<u32> = (row0..row0 + layout.rec_elems)
        .map(|r| {
            let h = &hint.data[r * p.n..(r + 1) * p.n];
            let interm = h
                .iter()
                .zip(&state.secret)
                .fold(0u32, |acc, (&a, &b)| acc.wrapping_add(a.wrapping_mul(b)));
            let noised = resp.answer[r].wrapping_sub(interm);
            (noised.wrapping_add(delta / 2) / delta) % p.p
        })
        .collect();
    notes::from_elements(&elems, layout.rec_bytes, p.bits_per_element)
}

pub fn run(n_records: u64, rec_bytes: usize, n_queries: usize) -> Result<Value, String> {
    let layout = Layout::new(n_records, rec_bytes)?;
    let p = layout.params;

    let t = Instant::now();
    let db = layout.build_db();
    let build_s = t.elapsed().as_secs_f64();

    let t = Instant::now();
    let out = setup_owned(db, p, None).map_err(|e| e.to_string())?;
    let setup_s = t.elapsed().as_secs_f64();
    let (hint, server) = (out.hint, out.server);
    let hint_bytes = hint.data.len() * 4;
    if hint_bytes != layout.hint_bytes() {
        return Err(format!("simplepir: hint holds {hint_bytes} B, layout says {}", layout.hint_bytes()));
    }

    let mut rows = Vec::new();
    let mut query_bytes = 0usize;
    let mut response_bytes = 0usize;
    for qi in 0..n_queries {
        let k = (qi as u64 * 7_919_993 + 12_345) % n_records;
        let t = Instant::now();
        let (state, q) = make_query(&layout, &server.a_seed, k)?;
        let query_s = t.elapsed().as_secs_f64();
        let t = Instant::now();
        let resp = respond(&server, &q.query).map_err(|e| e.to_string())?;
        let respond_s = t.elapsed().as_secs_f64();
        query_bytes = q.query.len() * 4;
        response_bytes = resp.answer.len() * 4;
        let t = Instant::now();
        let got = decode(&layout, &hint, &state, &resp, k);
        let decode_s = t.elapsed().as_secs_f64();
        let ok = got == notes::record(k, rec_bytes);
        if !ok {
            return Err(format!("simplepir: record {k} decoded wrong"));
        }
        rows.push(json!({"index": k, "client_query_s": query_s, "server_respond_s": respond_s,
                         "client_decode_s": decode_s, "correct": ok}));
    }

    Ok(json!({
        "scheme": "simplepir",
        "impl": "raven-isimplepir 65d1475",
        "n_records": n_records,
        "record_bytes": rec_bytes,
        "params": {"n": p.n, "log2_q": p.log2_q, "p": p.p, "bits_per_element": p.bits_per_element,
                   "L": p.l, "M": p.m, "rec_elems": layout.rec_elems, "recs_per_col": layout.recs_per_col},
        "privacy_set": n_records,
        "server_db_words": p.l * p.m,
        "build_db_s": build_s,
        "server_setup_s": setup_s,
        "hint_bytes": hint_bytes,
        "client_a_matrix_bytes": p.m * p.n * 4,
        "query_up_bytes": query_bytes,
        "response_down_bytes": response_bytes,
        "queries": rows,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use raven_isimplepir::{params::GAUSSIAN_SIGMA, setup::derive_a_matrix};
    use rand_core::RngCore;

    /// What a server could do if the client keyed its secret stream from the public seed: rebuild `s`,
    /// strip `A s`, and look for the one column carrying `delta`.
    fn replay_attack(layout: &Layout, a_seed: &[u8; SEED_BYTES], q: &[u32]) -> Option<usize> {
        let p = &layout.params;
        let mut rng = ChaCha20Rng::from_seed(*a_seed);
        let mut s = vec![0u32; p.n];
        let mut buf = [0u8; 4];
        for slot in &mut s {
            rng.fill_bytes(&mut buf);
            *slot = u32::from_le_bytes(buf);
        }
        let a = derive_a_matrix(a_seed, p).ok()?;
        let delta = p.delta();
        let bound = (12.0 * GAUSSIAN_SIGMA) as u32;
        let hits: Vec<usize> = (0..p.m)
            .filter(|&c| {
                let as_c = a[c * p.n..(c + 1) * p.n]
                    .iter()
                    .zip(&s)
                    .fold(0u32, |acc, (&x, &y)| acc.wrapping_add(x.wrapping_mul(y)));
                let d = q[c].wrapping_sub(as_c).wrapping_sub(delta);
                d < bound || d.wrapping_neg() < bound
            })
            .collect();
        (hits.len() == 1).then(|| hits[0])
    }

    #[test]
    fn small_database_round_trip() {
        let v = run(3_000, 736, 3).expect("run");
        assert_eq!(v["queries"].as_array().map(Vec::len), Some(3));
        let layout = Layout::new(3_000, 736).expect("layout");
        assert_eq!(v["hint_bytes"], layout.hint_bytes());
        assert_eq!(v["query_up_bytes"], layout.query_up_bytes());
        assert_eq!(v["response_down_bytes"], layout.response_down_bytes());
    }

    /// The 10^5 and 10^6 layouts behind RESULTS sections 2 and 3, pinned to the published byte counts.
    #[test]
    fn published_layout_bytes() {
        for (n, hint, up, down) in [
            (100_000u64, 32_194_560usize, 33_336usize, 31_440usize),
            (1_000_000, 104_632_320, 102_568, 102_180),
        ] {
            let layout = Layout::new(n, 736).expect("layout");
            assert_eq!(layout.hint_bytes(), hint, "hint at {n}");
            assert_eq!(layout.query_up_bytes(), up, "query at {n}");
            assert_eq!(layout.response_down_bytes(), down, "response at {n}");
        }
    }

    #[test]
    fn query_secret_is_not_replayable_from_public_seed() {
        let layout = Layout::new(3_000, 736).expect("layout");
        let a_seed = [9u8; SEED_BYTES];
        let mut recovered = 0;
        for k in [0u64, 17, 1_234, 2_999] {
            let (_, q) = make_query(&layout, &a_seed, k).expect("query");
            if replay_attack(&layout, &a_seed, &q.query) == Some(layout.locate(k).0) {
                recovered += 1;
            }
        }
        assert_eq!(recovered, 0, "server recovered {recovered} of 4 queried columns from the public seed");
    }
}
