//! pirbench: run one PIR scheme on the synthetic note database and print one JSON result.
//!
//! usage: pirbench <plan|simplepir|inspire-shard|inspire-fanout|inspire-shard-pre|inspire-fanout-pre> --n <records> [--record <bytes>]
//!        [--queries <q>] [--out <file>]
//! Threads: RAYON_NUM_THREADS (both schemes parallelise their server loops with rayon).

mod inspire_arm;
mod notes;
mod simplepir_arm;

use std::process::ExitCode;
use std::time::Instant;

fn peak_rss_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb * 1024)
}

fn arg<T: std::str::FromStr>(args: &[String], name: &str, default: Option<T>) -> Result<T, String> {
    match args.iter().position(|a| a == name) {
        Some(i) => args
            .get(i + 1)
            .ok_or(format!("{name} needs a value"))?
            .parse()
            .map_err(|_| format!("{name}: cannot parse {:?}", args[i + 1])),
        None => default.ok_or(format!("missing {name}")),
    }
}

/// Wire and memory sizes that follow from the parameters alone, for sizes too large to run under the cap.
fn plan(n: u64, rec: usize) -> Result<serde_json::Value, String> {
    let sp = simplepir_arm::Layout::new(n, rec)?;
    let p = sp.params;
    let d = raven_inspire::params::InspireParams::d2048().ring_dim;
    let cell = inspire_arm::cell_bytes(rec, d)?;
    let shards = n.div_ceil(d as u64);
    Ok(serde_json::json!({
        "n_records": n,
        "record_bytes": rec,
        "simplepir": {"L": p.l, "M": p.m, "p": p.p, "bits_per_element": p.bits_per_element,
                      "rec_elems": sp.rec_elems, "hint_bytes": sp.hint_bytes(), "query_up_bytes": sp.query_up_bytes(),
                      "response_down_bytes": sp.response_down_bytes(), "server_db_u32_bytes": p.l * p.m * 4,
                      "client_a_matrix_bytes": p.m * p.n * 4},
        "inspire": {"cell_bytes": cell, "n_shards": shards,
                    "server_columns_u64_bytes": shards * (cell as u64 / 2) * d as u64 * 8},
    }))
}

fn main_inner() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let scheme = args.get(1).ok_or("usage: pirbench <scheme> --n <records> ...")?.clone();
    let n: u64 = arg(&args, "--n", None)?;
    let rec: usize = arg(&args, "--record", Some(736))?;
    let queries: usize = arg(&args, "--queries", Some(3))?;
    let out: Option<String> = arg(&args, "--out", None::<String>).ok();

    if scheme == "plan" {
        let text = serde_json::to_string_pretty(&plan(n, rec)?).map_err(|e| e.to_string())?;
        println!("{text}");
        return Ok(());
    }
    let load_start = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let t = Instant::now();
    let mut v = match scheme.as_str() {
        "simplepir" => simplepir_arm::run(n, rec, queries)?,
        "inspire-shard" => inspire_arm::run(n, rec, queries, false, false)?,
        "inspire-fanout" => inspire_arm::run(n, rec, queries, true, false)?,
        "inspire-shard-pre" => inspire_arm::run(n, rec, queries, false, true)?,
        "inspire-fanout-pre" => inspire_arm::run(n, rec, queries, true, true)?,
        other => return Err(format!("unknown scheme {other:?}")),
    };
    v["wall_s"] = serde_json::json!(t.elapsed().as_secs_f64());
    v["loadavg_start"] = serde_json::json!(load_start.trim());
    v["loadavg_end"] = serde_json::json!(std::fs::read_to_string("/proc/loadavg").unwrap_or_default().trim());
    v["threads"] = serde_json::json!(rayon::current_num_threads());
    v["peak_rss_bytes"] = serde_json::json!(peak_rss_bytes());
    let text = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?;
    println!("{text}");
    if let Some(path) = out {
        std::fs::write(&path, text + "\n").map_err(|e| format!("write {path}: {e}"))?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match main_inner() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pirbench: {e}");
            ExitCode::FAILURE
        }
    }
}
