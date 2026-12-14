"""Print one table row per runs/*.json: bytes, medians of per-query times, peak RSS, load."""
import glob, json, os, sys

def med(q, k):
    xs = sorted(x[k] for x in q)
    return xs[len(xs) // 2]

d = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "..", "runs")
print("| scheme | N | record B | privacy set | hint B | CRS B | query up B | response down B | switched 36-bit down B | setup s | precompute s | respond s (median) | client query s | client decode s | peak RSS MiB | load start |")
print("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|")
runs = [json.load(open(f)) for f in glob.glob(os.path.join(d, "*.json"))]
for v in sorted(runs, key=lambda v: (v["scheme"], v["n_records"], v["record_bytes"])):
    q = v["queries"]
    up = v.get("query_up_bytes", v.get("query_up_bytes_first"))
    down = v.get("response_down_bytes", q[0].get("response_down_bytes"))
    crs = f"{v['crs_bytes']:,}" if "crs_bytes" in v else "n/a"
    sw = q[0].get("response_down_bytes_switched36")
    sw = f"{sw:,}" if sw is not None else "n/a"
    print(f"| {v['scheme']} | {v['n_records']:,} | {v['record_bytes']} | {v['privacy_set']:,} | {v['hint_bytes']:,} | {crs} | {up:,} | {down:,} | {sw} "
          f"| {v['server_setup_s']:.2f} | {v.get('server_precompute_s', 0):.2f} | {med(q, 'server_respond_s'):.4f} | {med(q, 'client_query_s'):.4f} "
          f"| {med(q, 'client_decode_s'):.4f} | {v['peak_rss_bytes'] // 2**20:,} | {v.get('loadavg_start', '').split(' ')[0]} |")
