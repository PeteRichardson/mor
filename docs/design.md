# mor — Design Document

*Last updated: 2026-03-30*

---

## Overview

`mor` is a Rust library and command-line tool for parsing and displaying the headers and load commands of Mach-O binaries — the executable format used by macOS and iOS. It is intended as a developer tool for inspecting compiled binaries, comparable to `otool -l` but with a simpler interface. The library surface is public, making it composable into other Rust tooling.

## Goals and Non-Goals

**Goals:**
- Parse the Mach-O fixed header (magic, CPU type/subtype, file type, flags, load command count/size)
- Display load commands, with structured output for `LC_SEGMENT_64`
- Handle universal (fat) binaries, selecting an architecture by name or defaulting to the host machine's arch
- Provide a clean, documented Rust library API alongside the CLI

**Non-Goals:**
- Full Mach-O binary rewriting or patching
- Symbol table or DWARF debug info parsing
- Disassembly
- Support for 32-bit fat binaries beyond basic header reading

---

## Architecture

`mor` follows a library-first design: all parsing logic lives in a Rust library crate (`src/`), and the CLI is implemented as an example (`examples/mor.rs`) that depends on it. This keeps the public API clean and makes the library independently usable without pulling in the CLI dependency (`clap`).

Parsing is done by hand — reading raw bytes from a `File` and interpreting them as little-endian integers. There is no dependency on a third-party Mach-O parsing crate; the format is simple enough that direct byte manipulation is straightforward and keeps the dependency tree minimal.

### Components

**`MachO` (src/lib.rs)**  
The top-level public struct and the primary entry point for library consumers. It wraps a `MachOHeader` and provides two parsing constructors: `from_path` (picks the first architecture in a fat binary) and `from_path_with_arch` (selects a specific `CpuType`). Fat binary detection reads the first 4 bytes as a big-endian magic to check for `0xcafebabe`/`0xbebafeca`, then iterates the fat architecture headers to find the matching offset before seeking to and reading the Mach-O header proper.

`MachO` also holds the path-dependent method `dump_commands`, which re-opens the file to stream through load commands. This separation exists because the initial parsing only reads the 32-byte header; load commands are parsed on demand.

**`MachOHeader` (src/macho_header.rs)**  
Holds the 8 fixed header fields as `u32` values and provides human-readable accessors for each. CPU type/subtype mappings, file type names, and individual flag predicates (`flag_pie`, `flag_noundefs`, etc.) are implemented as `match` statements against known constants sourced from Apple's `mach-o/loader.h`. The `dump()` method formats all fields into a single `println!` for display.

**`load_commands` module (src/load_commands/)**  
Two sub-parts:
- `lc_name(cmd: u32)` — A pure lookup function mapping raw load command IDs to their canonical string names (e.g. `0x80000028` → `"LC_MAIN"`). Covers all command IDs from XNU's `loader.h`, including dyld-required commands that have the high bit set.
- `SegmentCommand64` (lc_segment.rs) — Parses the body of an `LC_SEGMENT_64` command from a `Read` stream (16-byte segment name + five 64-bit fields + four 32-bit fields) and provides a `dump()` that prints segment name, VM address/size, file offset/size, max/initial protection formatted as `rwx` strings, section count, and flags.

**`CpuType` enum (src/lib.rs)**  
An enum of the six supported architectures with their raw constant values. `CpuType::from_str` accepts case-insensitive aliases (`"aarch64"` → `Arm64`, `"amd64"` → `X86_64`, etc.), allowing the CLI to accept the same arch strings that tools like `lipo` and the `ARCH` environment variable use.

**`mor` CLI (examples/mor.rs)**  
A `clap`-derived CLI that wraps the library. It resolves `--show` argument aliases (e.g. `h` → `headers`, `all` → all four types) into a canonical list of display types, then calls the appropriate `MachO` methods in order. Architecture selection follows a priority chain: `--arch` flag → `ARCH` environment variable → host machine architecture (via `std::env::consts::ARCH`). This matches the behavior of the `ARCH` variable used in Xcode build systems.

### Data Flow

When `mor /path/to/binary --show headers,commands` is run:

1. `clap` parses args; `--arch` or `$ARCH` is resolved to a `CpuType`.
2. `MachO::from_path_with_arch(path, arch)` opens the file, reads the first 4 bytes to determine if it's a fat binary, then seeks to the correct Mach-O slice offset and reads 32 bytes into a `MachOHeader`.
3. `MachOHeader::architecture()` validates the magic number; an error is returned if invalid.
4. For `"headers"`, `macho.dump()` delegates to `MachOHeader::dump()`, formatting all fields as a single block of text to stdout.
5. For `"commands"`, `macho.dump_commands(path)` re-opens the file, re-parses the fat header to find the slice offset, seeks past the Mach-O header, then iterates `n_cmds` times: reading the 8-byte `(cmd, cmdsize)` prefix, printing `lc_name(cmd)`, and for `LC_SEGMENT_64` additionally parsing the full body via `SegmentCommand64::from_reader`.

---

## Key Design Decisions

**Manual byte parsing over a Mach-O crate.** The Mach-O header and the subset of load commands currently needed are simple fixed-format structures. Parsing them directly from byte arrays keeps the dependency count at one (`clap`) and gives full control over error messages and field interpretation. The trade-off is that expanding to new command types requires writing more parsing code by hand.

**CLI as an example, not a binary.** `examples/mor.rs` is compiled via `[[example]]` in `Cargo.toml` rather than as a `src/main.rs`. This means the library crate has no dependency on `clap` — a consumer using only the library doesn't pay the compile cost. The downside is that `cargo install mor` won't work out of the box; users must `cargo run --example mor`.

**Architecture defaulting to host machine.** For universal binaries, `mor` defaults to `std::env::consts::ARCH` rather than always using the first slice. This matches developer intuition on Apple Silicon machines (where `arm64` is expected) without requiring an explicit flag for the common case.

---

## External Dependencies

| Dependency | Purpose |
|------------|---------|
| `clap 4.5` (with `derive`) | CLI argument parsing and `--help` generation for `examples/mor.rs` |

---

## Data Model

The Mach-O fixed header is 32 bytes:

```
magic_number  u32   File format identifier and byte order
cpu_type      u32   Architecture family (e.g. ARM64 = 0x0100000c)
cpu_subtype   u32   Architecture variant (e.g. ARMv8.5)
file_type     u32   Binary kind (MH_EXECUTE, MH_DYLIB, etc.)
n_cmds        u32   Number of load commands following the header
size_of_cmds  u32   Total byte size of all load commands
flags         u32   Bitfield of binary flags (PIE, NOUNDEFS, etc.)
reserved      u32   Unused in 32-bit; present for 64-bit alignment
```

A fat (universal) binary wraps multiple Mach-O slices. Its header is:
```
magic     u32   0xcafebabe (big-endian)
nfat_arch u32   Number of architecture slices
arch[]          20-byte per-arch entries: cpu_type, cpu_subtype, offset, size, align
```

---

## Configuration and Environment

- **`--arch` flag** or **`ARCH` environment variable**: selects an architecture slice from a universal binary. Accepts `arm64`, `x86_64`, `aarch64`, `amd64`, and others (see `CpuType::from_str`).
- **`--show` flag**: comma-separated list of display types. Defaults to `all` when omitted.
- No config files, no persistent state.

To build and run:
```bash
cargo build
cargo run --example mor -- /path/to/binary --show all
```

The `armls` file at the repository root is a sample arm64e Mach-O executable included as a convenient test target.

---

## Open Questions

- [ ] `dump_commands` re-parses the fat binary header independently of `from_path_with_arch`, and does not honor the `--arch` selection for load command display — it always picks the first slice. The arch selection logic should be unified.
- [ ] `segments` and `sections` display types in the CLI are stubs that print `"(not yet implemented)"`. `SegmentCommand64` can display segments, but the CLI hasn't been wired up to use it; sections have no parser yet.
- [ ] The `test_group_aliases` test in `examples/mor.rs` asserts `all.len() == 3` (and `l.len() == 2`), but the alias definitions map `all` to 4 types and `l` to 3. These tests appear to be stale and would fail if run.
- [ ] The library's `dump_commands` takes a `path: &str` parameter rather than reusing the already-opened file, requiring a second open. The method signature could accept an `impl Read + Seek` or simply reuse the file handle from construction.

---

## Document History

| Date | Change |
|------|--------|
| 2026-03-30 | Initial document generated from codebase |
