# Memory-cap boundary evidence

Every cell below ran as `bash scripts/run.sh <scheme> <N> 736 <queries> 8` inside a user scope started by
`systemd-run --user --scope -p MemoryMax=10G -p MemorySwapMax=0`, under `timeout`. Exit code 143 (128 + 15,
SIGTERM) is what the run reports when systemd stops the scope; the systemd user journal line for the scope (host
name and scope id removed) gives the reason, `oom-kill`, and is quoted. Both describe the same event.

| UTC start | Cell | Queries | Exit | Journal line for the scope |
|---|---|---:|---:|---|
| 2026-12-14T04:41:05Z | simplepir 10,000,000 | 3 | 143 | `04:41:15 ... Failed with result 'oom-kill'.` (9 s after start) |
| 2026-12-14T05:12:29Z | simplepir 4,000,000 | 1 | 143 | `05:12:42 ... Failed with result 'oom-kill'.` |
| 2026-12-14T05:12:40Z | inspire-fanout-pre 1,500,000 | 1 | 143 | `05:16:33 ... Failed with result 'oom-kill'.` |
| 2026-12-14T05:16:32Z | inspire-fanout 2,000,000 | 1 | 0 | ran: peak RSS 10,531,201,024 B (10,043 MiB), `results/measured/inspire-fanout-2000000-736-t8.json` |
| 2026-12-14T05:28:49Z | inspire-fanout 3,000,000 | 1 | 143 | `05:29:10 ... Failed with result 'oom-kill'.` |
| 2026-12-14T07:37:27Z | simplepir 4,000,000 (independent repeat from a fresh clone) | 1 | 143 | `07:37:35 ... Failed with result 'oom-kill'.` |

To reproduce a boundary:

```bash
systemd-run --user --scope -p MemoryMax=10G -p MemorySwapMax=0 -- bash scripts/run.sh simplepir 4000000 736 1
journalctl --user --since -10min | grep oom-kill
```
