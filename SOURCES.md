# Sources

Every source found for this benchmark, with what was reused or learned. Read dates are 2026-12-13 or 2026-12-14 (UTC).

## Used as code (Cargo git dependencies, pinned by commit, not vendored)

| Source | Link | Licence | What we use |
|---|---|---|---|
| raven-isimplepir | https://github.com/hisoka-io/iSimplePIR @ `65d1475` | MIT | SimplePIR setup (hint `H = D * A`), query and respond. Our harness lays records down columns and decodes the record's rows itself. |
| raven-inspire | https://github.com/hisoka-io/inspire-rs @ `2cc8f31` | Apache-2.0 (fork of igor53627/inspire-rs, MIT OR Apache-2.0) | InsPIRe setup, client session, seeded query, InspiRING respond (with and without the per-shard packing precompute), extract. |

## Papers (read: abstracts and author lists from ePrint, 2026-12-14 04:52Z, re-read 13:35Z)

The 13:35Z re-read of 2022/949, 2025/1352, 2026/1934 and 2026/3025 gave the same figures as the first read. The
SimplePIR figures were also read on the USENIX Security 2023 presentation page
(https://www.usenix.org/conference/usenixsecurity23/presentation/henzinger): 121 MB hint for 1 GB, 242 KB per query,
10 GB/s per core.

| Paper | Link | What we took |
|---|---|---|
| SimplePIR and DoublePIR, Henzinger, Hong, Corrigan-Gibbs, Meiklejohn, Vaikuntanathan (USENIX Security 2023) | https://eprint.iacr.org/2022/949 | Parameters (n = 1024, q = 2^32, Table 16 for p). Abstract figures used as a cross-check: a 1 GB database gives a 121 MB hint and 242 KB per query. |
| InsPIRe, Mahdavi, Patel, Seo, Yeo (IEEE S&P 2026) | https://eprint.iacr.org/2025/1352 | The scheme of the InsPIRe arm. Silent preprocessing, InspiRING packing. The bench measures the library fork (raven-inspire), sharded at 2,048 records per query, with its unswitched and 36-bit mod-switched responses. |
| ReinsPIRe, same authors | https://eprint.iacr.org/2026/1934 | Named as a newer baseline: 5.9 GB/s per server core (abstract). Not measured here. |
| EpochPIR, same authors | https://eprint.iacr.org/2026/3025 | The epoch-hint idea: one RLWE secret serves d consecutive SimplePIR queries. Abstract: 256 B entry, 8 GB database, 74 KB per query at 10.7 GB/s single core; a variant at 26 KB per query. No public implementation located on 2026-12-14; a modelled row is the next milestone. |
| Incremental single-server PIR (iSimplePIR), Lu, Xu, Li, Wang, Cui | https://eprint.iacr.org/2026/030 | Entry-level incremental hint updates (the append path a note database needs). |
| Oblivious message retrieval, Liu and Tromer | https://eprint.iacr.org/2021/1256 | Related work: detection (unknown index) differs from retrieval (known index). |
| UnifOMR (CCS 2026) | https://eprint.iacr.org/2026/910 | Related work: argues OMR reduces to PIR. |

## Transitive Rust dependencies

`Cargo.lock` resolves 64 packages: this crate, the two PIR libraries above and 61 crates.io crates. Every licence
expression offers a permissive option: 45 `MIT OR Apache-2.0`, 6 `MIT` alone (including raven-isimplepir), 1
`Apache-2.0` alone (raven-inspire), and one each of `Apache-2.0 OR MIT`, `MIT/Apache-2.0`, `Unlicense OR
MIT`, `BSD-3-Clause` (subtle), `(MIT OR Apache-2.0) AND Unicode-3.0` (unicode-ident) and `MIT OR Apache-2.0 OR
LGPL-2.1-or-later` (r-efi, used here under MIT OR Apache-2.0), plus 3 `Apache-2.0 WITH LLVM-exception OR Apache-2.0
OR MIT` and 2 `BSD-2-Clause OR Apache-2.0 OR MIT`. Read with `cargo metadata --locked` (cargo 1.98.1, 2026-12-14).

## Prior systems and notes (read for design, nothing copied)

| Source | Link | Licence | What we learned |
|---|---|---|---|
| Nethermind out-of-band private transfers | https://github.com/NethermindEth/oob-private-transfers @ `76cbf12` | Apache-2.0 | 736 B encrypted note records retrieved with SimplePIR; its `core/simplepir/AUDIT.md` documents the upstream seed-replay hazard (client secrets from a stream keyed by the public seed). Our record size and the regression test in `src/simplepir_arm.rs` follow it. |
| SimplePIR Go reference | https://github.com/ahenzinger/simplepir @ `e9020b0` | MIT | Ported by raven-isimplepir; not called directly. |
| YPIR, Menon and Wu | https://github.com/menonsamir/ypir @ `a73e550` | MIT | Candidate third arm, the next milestone. |
| Sharded PIR design for the Ethereum state, Atiia and Lee | https://ethresear.ch/t/sharded-pir-design-for-the-ethereum-state/24552 | forum post | Framing of PIR overheads for Ethereum state. |
| PIR-Eng-Notes | https://github.com/0xalizk/PIR-Eng-Notes | no licence (read only) | Reported numbers from 30 single-server PIR papers; this repo adds measured ones. |
| Bitcoin-PIR | https://github.com/Bitcoin-PIR/Bitcoin-PIR | MIT OR Apache-2.0 | Live UTXO lookups over several PIR schemes; harness pattern reference. |
| Zcash zinder issue 708 | https://github.com/ZcashFoundation/zinder/issues/708 | MIT | A sidecar interface for PIR over note payloads by position. |
| Aztec note discovery docs | https://docs.aztec.network/developers/docs/foundational-topics/advanced/storage/note_discovery | docs | Says OMR and PIR "are currently impractical in production due to computational costs" (read 2026-12-14); this bench reports measured costs at note-database sizes. |
| Google hintless_pir, brave frodo-pir (MPL-2.0), google private-membership | github.com | various | Alternative arms, not used. |
