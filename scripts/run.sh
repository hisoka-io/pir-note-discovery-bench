#!/usr/bin/env bash
# run.sh <scheme> <n_records> [record_bytes] [queries] [threads]
# Builds once, runs one cell, writes runs/<scheme>-<n>-<record>-t<threads>.json and a log beside it.
# Memory: wrap this in a cgroup cap (systemd-run --user --scope -p MemoryMax=10G) when the cell is large;
# a run that hits the cap ends with the scope's oom-kill result, recorded in RESULTS.md section 4.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
scheme=$1; n=$2; rec=${3:-736}; queries=${4:-3}; threads=${5:-8}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$here/target}
cargo build --release --manifest-path "$here/Cargo.toml" >/dev/null
mkdir -p "$here/runs"
base="$here/runs/$scheme-$n-$rec-t$threads"
RAYON_NUM_THREADS=$threads "$CARGO_TARGET_DIR/release/pir-note-discovery-bench" "$scheme" --n "$n" --record "$rec" \
  --queries "$queries" --out "$base.json" 2>&1 | tee "$base.log"
