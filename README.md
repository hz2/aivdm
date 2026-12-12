# aivdm

[![crates.io](https://img.shields.io/crates/v/aivdm.svg)](https://crates.io/crates/aivdm)
[![docs.rs](https://img.shields.io/docsrs/aivdm)](https://docs.rs/aivdm)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![no_std](https://img.shields.io/badge/no__std-yes-brightgreen.svg)](#)

A `no_std`, allocation-free parser and encoder for **AIS** (Automatic
Identification System) messages, per **ITU-R M.1371**, as carried over NMEA
0183 `!AIVDM`/`!AIVDO` sentences.

- **All 27 message types**, decode and encode, verified against a corpus of
  real, independently-decoded AIS captures (not just synthetic round trips).
- **`no_std`, no `alloc`**: works on bare-metal targets with no allocator.
  Multi-fragment sentence reassembly uses a fixed-capacity, caller-sized
  buffer instead of a growable one.
- **Zero mandatory dependencies.** The bit-level codec is hand-rolled: AIS's
  irregular field widths (6, 12, 22, 27, 28, 30, 38 bits, ...) and spec-fixed
  sentinel values don't map cleanly onto byte-aligned derive macros.
- **`#![forbid(unsafe_code)]`.** AIS messages are small (well under 1100
  bits); there's no meaningful performance case for unsafe here.
- **A C FFI** ([`aivdm-ffi`](crates/aivdm-ffi)) for calling the decoder from
  C or any language with a C FFI, with a header that `nix flake check` diffs
  against the source and a linked, running smoke test.

**Try it in your browser:** [hz2.github.io/aivdm](https://hz2.github.io/aivdm/):
paste a AIS (ship and aircraft position) message and it is decoded locally by this crate compiled to
WebAssembly. The page source and build script are in [`demo/`](demo).

## Crates

| Crate | Description |
| --- | --- |
| [`aivdm`](crates/aivdm) | The `no_std`, no-`alloc` parser/encoder library. |
| [`aivdm-cli`](crates/aivdm-cli) | A small command-line decoder (installs as `aivdm`). |
| [`aivdm-ffi`](crates/aivdm-ffi) | Decode-only C FFI bindings. |

## Quick start

```rust
let msg = aivdm::decode_line("!AIVDM,1,1,,B,15M67FC000G?ufbE`FepT@3n00Sa,0*5C")?;

let aivdm::AisMessage::PositionReportClassA(report) = msg else {
    panic!("expected a position report");
};

println!("mmsi={} lat={:?} lon={:?}",
    report.mmsi,
    report.latitude.as_degrees(),
    report.longitude.as_degrees(),
);
```

`decode_line` handles single-fragment sentences, which cover the large
majority of AIS traffic. For multi-part messages, parse each line with
[`Sentence::parse`](https://docs.rs/aivdm/latest/aivdm/nmea/struct.Sentence.html)
and feed the fragments through a
[`FragmentAssembler`](https://docs.rs/aivdm/latest/aivdm/nmea/struct.FragmentAssembler.html)
(a fixed-capacity buffer sized by you, so it works without an allocator),
then decode the reassembled payload with `decode_payload`.

Encoding mirrors decoding:

```rust
let mut buf = [0u8; 64];
let (armored, fill_bits) = aivdm::encode_payload(&msg, &mut buf)?;
```

Add it to a project with:

```sh
cargo add aivdm
```

### From C

```c
#include "aivdm.h"

AivdmError err;
AivdmMessage *msg = aivdm_decode_line(line, &err);
if (msg != NULL) {
    double lat, lon;
    if (aivdm_message_position(msg, &lat, &lon)) {
        printf("mmsi=%u lat=%f lon=%f\n", aivdm_message_mmsi(msg), lat, lon);
    }
    aivdm_message_free(msg);
}
```

See [`crates/aivdm-ffi`](crates/aivdm-ffi) for the full API and
[`crates/aivdm-ffi/tests/smoke.c`](crates/aivdm-ffi/tests/smoke.c) for a
complete, working example. `cargo build -p aivdm-ffi` produces
`libaivdm_ffi.{a,so}` alongside the checked-in
`crates/aivdm-ffi/include/aivdm.h`; consumers who want a polished,
`pkg-config`-discoverable `libaivdm` can instead use
[`cargo-c`](https://github.com/lu-zero/cargo-c) (`cargo capi build`).

## Message type coverage

All 27 ITU-R M.1371 message types are implemented, decode and encode:

| Types | What |
| --- | --- |
| 1, 2, 3 | Position Report Class A |
| 4, 11 | Base Station Report / UTC and Date Response |
| 5 | Static and Voyage Related Data |
| 6, 8, 25, 26 | Binary Addressed/Broadcast Messages |
| 7, 13 | Binary / Safety Related Acknowledge |
| 9 | Standard SAR Aircraft Position Report |
| 10 | UTC and Date Inquiry |
| 12, 14 | Addressed / Broadcast Safety Related Message |
| 15 | Interrogation |
| 16 | Assignment Mode Command |
| 17 | DGNSS Broadcast Binary Message |
| 18, 19 | Standard / Extended Class B Position Report |
| 20 | Data Link Management Message |
| 21 | Aid-to-Navigation Report |
| 22 | Channel Management |
| 23 | Group Assignment Command |
| 24 | Static Data Report (Class B, Parts A/B) |
| 27 | Long Range AIS Broadcast |

Position reports, static/voyage data, base station reports, and the Class B
variants were checked against real captured sentences with hand-verified
field values. The rarer control/management types were additionally
cross-referenced against [`libais`](https://github.com/schwehr/libais)'s
well-tested decoder and its real-world test corpus — see
[`crates/aivdm/tests/real_world_corpus.rs`](crates/aivdm/tests/real_world_corpus.rs).

## Building

This project is built and checked with [Nix](https://nixos.org/):

```sh
nix develop        # dev shell: toolchain, rust-analyzer, cbindgen, cargo-c
nix flake check -L # fmt, clippy (pedantic), tests, no_std/no_alloc
                    # cross-compile verification, FFI header-diff, FFI smoke test
nix build           # aivdm-cli (default package)
nix build .#aivdm-ffi
```

`nix flake check -L` is the whole gate: it runs on our own machines before
every release, and there is no hosted CI.

Without Nix, a standard `cargo build` / `cargo test` from the workspace root
also works with a recent stable Rust toolchain (edition 2024, MSRV tracked
in `Cargo.toml`).

## Fuzzing

`fuzz/` holds [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) targets
that feed arbitrary bytes to the decoders, including targets that skip the
checksum so random inputs reach the message decoders instead of failing the
CRC. Last run 2026-12-09, five minutes per target, no crashes:

| target | input | runs |
| --- | --- | --- |
| `decode_payload` | armored payload, no checksum in the way | 18,804,544 |
| `decode_line` | whole NMEA line | 34,463,290 |

```sh
nix develop .#fuzz -c sh -c 'cd fuzz && cargo fuzz run decode_payload'
```

This is testing, not proof. Kani below proves the bit layer, each message
decoder and parts of the sentence parser; a single proof over the whole
decoder does not fit in memory (see the gaps listed there).

## Formal verification

The decoder is checked with [Kani](https://github.com/model-checking/kani), a
bounded model checker for Rust. Where the test suite samples inputs, these
harnesses (gated behind `#[cfg(kani)]`, so they add nothing to normal builds)
prove properties over every input in a stated bound.

A direct proof over the whole decoder did not finish: unrolling the bit
reader's per-bit loop at every field read blows up
([#7](https://github.com/hz2/aivdm/issues/7)). So `BitReader::read_u64` has a
Kani function contract that is verified once, and the decoder proofs use
`#[kani::stub_verified]` to call that contract instead of the loop:

- an `Ok` value fits in the requested width;
- the position advances by exactly `nbits` on `Ok`;
- the position is unchanged on an error, and the position stays inside the
  data.

What is proved. Each harness is run on its own; times are one run on a laptop
under a 3 GB cap.

| harness | claim | bound | time |
| --- | --- | --- | --- |
| `bits::reader::kani_proofs::read_u64_contract` | the `read_u64` contract holds | 12-byte buffer, any reader state, any `nbits` | 18s |
| `bits::reader::kani_proofs::read_u64_never_panics` | `read_u64` never panics | 4-byte buffer | 1s |
| `bits::reader::kani_proofs::read_i64_never_panics` | `read_i64` never panics | 4-byte buffer | 2s |
| `bits::kani_proofs::write_read_u64_roundtrip` | write then read recovers the value | every width `1..=64` | 18s |
| `bits::kani_proofs::write_read_signed_roundtrip` | same, signed | every width `1..=64` | 23s |
| `string::kani_proofs::armor_roundtrip` | six-bit armor alphabet round-trips | all 64 values | 2s |
| `message::proofs::<type>_decode` | each message decoder never panics (22 harnesses, listed below) | payloads up to the length in the next column, symbolic length and fill bits | 3s to 54s each |
| `message::types::aid_to_navigation::kani_proofs::aid_to_navigation_decode_never_panics` | type 21 decode never panics | payloads up to 28 chars | 34s |
| `nmea::proofs::valid_sentence_parses` | a valid sentence parses with the right fields | one literal line | 6s |
| `nmea::proofs::wrong_checksum_is_a_mismatch` | a bad checksum is reported as a mismatch | one literal line | 4s |
| `nmea::proofs::{missing_start,missing_checksum_marker,short_checksum,empty_line}_is_malformed` | a malformed sentence is rejected | one literal line each | 3s each |
| `proofs::valid_payload_decodes_ok` | a real type 1 payload decodes `Ok` to the expected message | 28 chars, no stubs | 9s |
| `proofs::wrong_checksum_line_is_rejected` | `decode_line` rejects a bad checksum | one literal line | 5s |
| `proofs::malformed_line_is_rejected` | `decode_line` rejects a line with no start character | one literal line | 9s |

The message decoder harnesses (`message::proofs`) and the payload bound each
uses, in armored characters: `position_report_a_decode` 28,
`base_station_decode` 28, `static_voyage_decode` 71,
`binary_addressed_decode` 40, `acknowledge_decode` 28,
`binary_broadcast_decode` 40, `sar_aircraft_decode` 28,
`utc_inquiry_decode` 12, `safety_addressed_decode` 40,
`safety_broadcast_decode` 40, `interrogation_decode` 27,
`assignment_command_decode` 24, `dgnss_broadcast_decode` 40,
`position_report_b_decode` 28, `position_report_b_ext_decode` 52,
`data_link_decode` 27, `channel_management_decode` 28,
`group_assignment_decode` 27, `static_data_report_decode` 28,
`single_slot_binary_decode` 40, `multi_slot_binary_decode` 40,
`long_range_decode` 16. For the fixed-length types the bound is the full
message length, so those proofs reach both `Ok` and a bit error. The binary
and text types (6, 8, 12, 14, 17, 25, 26) can be much longer on the wire, up
to about 1008 bits; they are proved only up to 40 chars (240 bits), not their
maximum length.

Each decoder harness carries `kani::cover!` checks, so it is shown
non-vacuous: both an `Ok` result and a bit error are reachable.

Not covered:

- The whole decoder as one proof, and the type dispatch in
  `AisMessage::decode`. A harness over `decode_payload` with every decoder
  inlined ran out of 3 GB even at 4 payload characters, so the decoders are
  proved one at a time and the dispatch `match` is not. The glue
  (`decode_line` calling `Sentence::parse` then `decode_payload`) is covered
  by the tests, the fuzz targets and the literal-line proofs above only.
- Sentence parsing for arbitrary input. `str::trim` and `str::from_utf8`
  over unconstrained bytes exhaust 3 GB or run past 15 minutes, so the
  sentence harnesses use literal lines. That is a handful of cases, not a
  proof over all lines. To close this gap, give `Sentence::parse` a byte
  entry point so no `&str` has to be built from symbolic bytes.
- Type 21 (aid to navigation) is proved only up to 28 chars, which reaches
  the name and not the end of the message, so no `Ok` result is reached; its
  name extension (`append_fixed_str`, which goes through `str::from_utf8`)
  is stubbed out and not proved. A 46-char bound ran out of memory.
- The `read_u64` contract is verified over a 12-byte buffer, yet the decoder
  proofs stub it for longer payloads (up to 71 chars). The contract is stated
  for any reader state, and its body has no data-dependent size, but the
  proof does not show it past 12 bytes.
- `BitReader::read_sixbit_ascii` was rewritten from `iter_mut().take(n)` to
  an indexed `while` loop, and `Sentence::parse` now scans bytes instead of
  using `strip_prefix`, `split_once` and `split`; iterator adapters and char
  patterns do not verify in a usable time. Behaviour is unchanged and the
  tests pass.
- Panic freedom, contracts and the listed round trips only. Decoded values
  are not checked against ITU-R M.1371; the tests and the real-world corpus
  do that.

Kani requires its own toolchain download (a pinned nightly + CBMC), which
needs network access and isn't run inside the hermetic Nix sandbox, so it's
a manual step rather than part of `nix flake check`. The workspace
`Cargo.toml` enables the unstable `function-contracts` and `stubbing`
features, so a plain `cargo kani` picks them up. Run one harness at a time
under a memory cap:

```sh
cargo install --locked kani-verifier
cargo kani setup
systemd-run --user --scope -p MemoryMax=3G -p MemorySwapMax=0 \
  cargo kani -p aivdm --harness read_u64_contract
```

Replace `read_u64_contract` with any harness name from the tables above.

## License

MIT. See [LICENSE](LICENSE).
