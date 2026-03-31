# mor — Design Document

*Last updated: 2026-03-31*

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

The standalone function `macho_slice_offset(path, arch)` encapsulates the fat binary navigation logic and is used by all `MachOEnumerable` implementations as a shared foundation.

**`MachOHeader` (src/macho_header.rs)**  
Holds the 8 fixed header fields as `u32` values and provides human-readable accessors for each. CPU type/subtype mappings, file type names, and individual flag predicates (`flag_pie`, `flag_noundefs`, etc.) are implemented as `match` statements against known constants sourced from Apple's `mach-o/loader.h`. The `dump()` method formats all fields into a single `println!` for display.

**Traits (src/traits.rs)**  
Two traits define the display and enumeration contracts:
- `ParsableItem` — `summary(&self) -> String` (one-line for `list`) and `detail(&self)` (full output for `dump`)
- `MachOEnumerable: Sized` — `enumerate(path, arch) -> Result<Vec<(usize, Self)>>` constructs typed items from a binary file

All parsable Mach-O types implement both traits, making them self-contained: each type knows how to enumerate itself from a file and render as summary or detail.

**`LoadCommand` enum (src/load_commands/load_command.rs)**  
A typed enum with three variants: `Segment64(SegmentCommand64)`, `LoadDylib { path, timestamp, current_version, compat_version }`, and `Unknown { cmd, cmdsize }`. The `cmd_id()` method returns the raw command ID, and `name()` delegates to `lc_name(self.cmd_id())` for all variants — `lc_name` remains the single source of truth for ID→name mapping. Its `MachOEnumerable` implementation parses all load commands from a file, matching `cmd` values to build the appropriate variant.

**`load_commands` module (src/load_commands/)**  
Three sub-parts:
- `lc_name(cmd: u32)` — A pure lookup via binary search on a sorted `const` slice (`LC_COMMANDS` in `lc_table.rs`) mapping raw load command IDs to their canonical string names (e.g. `0x80000028` → `"LC_MAIN"`). Covers all command IDs from XNU's `loader.h`, including dyld-required commands that have the high bit set.
- `LoadCommand` (load_command.rs) — Typed enum described above.
- `SegmentCommand64` (lc_segment.rs) — Parses the body of an `LC_SEGMENT_64` command from a `Read` stream (16-byte segment name + five 64-bit fields + four 32-bit fields) and provides a `dump()` that prints segment name, VM address/size, file offset/size, max/initial protection formatted as `rwx` strings, section count, and flags. Its `MachOEnumerable` implementation delegates to `LoadCommand::enumerate` and filters for `Segment64` variants.

**`CpuType` enum (src/lib.rs)**  
An enum of the six supported architectures with their raw constant values. `CpuType::from_str` accepts case-insensitive aliases (`"aarch64"` → `Arm64`, `"amd64"` → `X86_64`, etc.), allowing the CLI to accept the same arch strings that tools like `lipo` and the `ARCH` environment variable use.

**`mor` CLI (examples/mor.rs)**  
A `clap`-derived CLI with two subcommands: `dump` and `list`. `dump [TYPES...] FILE` renders full detail for the specified types; omitting types dumps all four (headers, commands, segments, sections). The last positional argument is always treated as the file. `list TYPE FILE` prints one-line summaries. Architecture selection follows a priority chain: `--arch` flag → `ARCH` environment variable → host machine architecture (via `std::env::consts::ARCH`). This matches the behavior of the `ARCH` variable used in Xcode build systems.

### Data Flow

When `mor dump headers commands /path/to/binary` is run:

1. `clap` collects all positional args; the last is the file, the rest are parsed as dump types. `--arch` or `$ARCH` is resolved to a `CpuType`.
2. For `"headers"`, `MachOHeader::enumerate(path, arch)` calls `MachO::from_path_with_arch`, clones the header, and returns it. `detail()` delegates to `MachOHeader::dump()`.
3. For `"commands"`, `LoadCommand::enumerate(path, arch)` calls `macho_slice_offset` to find the correct Mach-O slice, reads the header to get `n_cmds`, then iterates all load commands — matching `cmd` values to construct typed `LoadCommand` variants (`Segment64`, `LoadDylib`, `Unknown`). `detail()` renders each command's full information.
4. The `list` subcommand uses the same `enumerate` path but calls `summary()` instead of `detail()`, printing one line per item.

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
- **Subcommands**: `dump` (full detail) and `list` (one-line summaries). `dump` accepts optional type names as positional args before the file; `list` takes a single type argument.
- No config files, no persistent state.

To build and run:
```bash
cargo build
cargo run --example mor -- dump /path/to/binary          # dumps all types
cargo run --example mor -- dump headers /path/to/binary
cargo run --example mor -- dump headers commands /path/to/binary
cargo run --example mor -- list commands /path/to/binary
```

The `armls` file at the repository root is a sample arm64e Mach-O executable included as a convenient test target.

---

## Open Questions

- [ ] `sections` and `symbols` in the CLI are stubs that print `"(not yet implemented)"`. Sections have no parser yet; symbols require `LC_SYMTAB` parsing.
- [ ] Additional `LoadCommand` variants (e.g. `LC_UUID`, `LC_BUILD_VERSION`, `LC_MAIN`) could be added as typed enum variants for richer display.

---

## Document History

| Date | Change |
|------|--------|
| 2026-03-30 | Initial document generated from codebase |
| 2026-03-31 | Updated for trait-based architecture (ParsableItem, MachOEnumerable, LoadCommand enum, subcommand CLI) |
