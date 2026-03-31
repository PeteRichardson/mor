# Plan: CLI Subcommands + ParsableItem Trait

**Date:** 2026-03-31  
**Status:** Approved, not yet implemented

---

## TL;DR

Introduce two traits (`ParsableItem` for display, `MachOEnumerable` for file parsing), a `LoadCommand` enum (Segment64, LoadDylib, Unknown variants), and rewrite the CLI to use clap subcommands (`dump` / `list`). Each Mach-O type becomes self-contained — it knows how to enumerate itself from a file and render as a one-line summary or full detail.

---

## New CLI Interface

```
mor [--arch ARCH] dump [TYPES...] FILE
mor [--arch ARCH] list TYPE FILE
```

- `TYPES` is zero or more space-separated values: `headers`, `commands`, `segments`, `sections`
- `dump` with no types → dumps all four
- `list` takes exactly one type: `commands`, `segments`, `sections`, `symbols`
- `--arch` is a global flag (before subcommand); `$ARCH` env var still supported

### Examples

```bash
mor dump headers ./armls
mor dump commands segments ./armls
mor dump ./armls                      # all types
mor list commands ./armls             # one summary line per load command
mor list segments ./armls             # one summary line per segment
mor --arch arm64 dump headers ./armls
```

---

## Architecture: Two Traits

Defined in `src/traits.rs` (new file), exported from `src/lib.rs`.

### `ParsableItem`

Used by the `dump` and `list` CLI dispatch.

```rust
pub trait ParsableItem {
    fn summary(&self) -> String;  // one-line, used by `list`
    fn detail(&self);             // full output, used by `dump`
}
```

### `MachOEnumerable`

Encapsulates file-based construction of a sequence of typed items.

```rust
pub trait MachOEnumerable: Sized {
    fn enumerate(
        path: &str,
        arch: Option<CpuType>,
    ) -> Result<Vec<(usize, Self)>, Box<dyn std::error::Error>>;
}
```

---

## Implementation Phases

### Phase 1 — Traits (`src/traits.rs` — new file)
- Define `ParsableItem` and `MachOEnumerable`
- Export both from `src/lib.rs`

### Phase 2 — Shared parsing helper (`src/lib.rs`)
- Extract `macho_slice_offset(path: &str, arch: Option<CpuType>) -> Result<u64>` from the duplicated fat-binary navigation in `from_path_with_arch` and `dump_commands`
- All `MachOEnumerable::enumerate` impls call this first
- **Implement and verify this before any trait impls** — it is the shared foundation

### Phase 3 — `LoadCommand` enum (`src/load_commands/load_command.rs` — new file)
- Define enum with three variants:
  - `Segment64(SegmentCommand64)` — reuses existing struct
  - `LoadDylib { path: String, timestamp: u32, current_version: u32, compat_version: u32 }`
  - `Unknown { cmd: u32, cmdsize: u32 }`
- Add `cmd_id(&self) -> u32` method: returns the constant cmd ID for typed variants (e.g. `0x19` for `Segment64`, `0x0c` for `LoadDylib`), or the stored `cmd` field for `Unknown`
- Add `name(&self) -> &'static str` method: delegates to `lc_name(self.cmd_id())` for **all** variants uniformly — `lc_name` remains the single source of truth for ID→name mapping
- Impl `ParsableItem`:
  - `summary`: `self.name()` for Unknown and Segment64; `"LC_LOAD_DYLIB: /path"` for LoadDylib
  - `detail`: cmd id + name + size for Unknown; existing segment output for Segment64; path + all version fields for LoadDylib
- Impl `MachOEnumerable`: parse all `n_cmds` load commands from file using `macho_slice_offset`, match `cmd` to build the right variant
- Note on `LoadDylib` parsing: the `name_offset` field (u32, offset within the LC to the C string) is variable — use the actual offset value, not a hardcoded 24
- Wire into `src/load_commands/mod.rs`: `pub mod load_command; pub use load_command::LoadCommand;`

### Phase 4 — Trait impls on existing types

**`MachOHeader`** (`src/macho_header.rs`):
- Derive `Clone` (8 u32 fields, trivial)
- Impl `ParsableItem`:
  - `summary`: e.g. `"ARM64 MH_EXECUTE, 15 commands"`
  - `detail`: delegates to existing `dump()` output
- Impl `MachOEnumerable`: calls `MachO::from_path_with_arch`, returns `vec![(0, header.clone())]`
  - Requires new `MachO::header(&self) -> &MachOHeader` accessor (added in Phase 5)

**`SegmentCommand64`** (`src/load_commands/lc_segment.rs`):
- Impl `ParsableItem`:
  - `summary`: e.g. `"__TEXT  0x100000000..+0x8000  r-x"`
  - `detail`: delegates to existing `dump()` output
- Impl `MachOEnumerable`: delegates to `LoadCommand::enumerate`, filters `Segment64` variants
  - *Depends on Phase 3 completing first*

### Phase 5 — `lib.rs` cleanup
- Add `MachO::header(&self) -> &MachOHeader` accessor
- Remove `MachO::dump_commands` (replaced by `LoadCommand::enumerate`)
- Update public re-exports: add `ParsableItem`, `MachOEnumerable`, `LoadCommand`

### Phase 6 — CLI rewrite (`examples/mor.rs`)
- Replace `Args` with clap `Subcommand`-based structure:
  ```
  Cli { #[arg(global=true)] arch: Option<String>, command: Command }
  Command::Dump { types: Vec<DumpType>, file: String }
  Command::List { type_: ListType, file: String }
  ```
- `DumpType: ValueEnum` — `Headers`, `Commands`, `Segments`, `Sections`
- `ListType: ValueEnum` — `Commands`, `Segments`, `Sections`, `Symbols`
- `Dump` with empty types → all four in order
- `List` calls `T::enumerate()` then prints `summary()` per item
- `list symbols` → prints `"(not yet implemented)"`
- Remove `parse_show_types` function and all 14 of its tests
- Keep `get_current_machine_arch`

---

## Files Changed

| File | Change |
|------|--------|
| `src/traits.rs` | NEW — `ParsableItem`, `MachOEnumerable` |
| `src/load_commands/load_command.rs` | NEW — `LoadCommand` enum + impls |
| `src/load_commands/mod.rs` | Add `load_command` module and re-export |
| `src/macho_header.rs` | Derive `Clone`, impl both traits |
| `src/load_commands/lc_segment.rs` | Impl both traits |
| `src/lib.rs` | Extract `macho_slice_offset`, add `header()` accessor, remove `dump_commands`, update re-exports |
| `examples/mor.rs` | Full rewrite — subcommand CLI, remove `parse_show_types` |

---

## Verification

1. `cargo test` — all existing tests pass
2. `mor dump headers ./armls` → same header block as before
3. `mor dump commands ./armls` → LC listing including dylib paths for LC_LOAD_DYLIB entries
4. `mor dump commands segments ./armls` → both types rendered in full detail
5. `mor dump ./armls` → all four types
6. `mor list commands ./armls` → one summary line per load command
7. `mor list segments ./armls` → one summary line per segment
8. `mor --arch arm64 dump headers ./armls` → global arch flag respected
9. `mor dump --help` and `mor list --help` show generated clap usage

---

## Key Decisions

- **Two traits** (`ParsableItem` + `MachOEnumerable`) rather than one — separates display concerns from file I/O concerns, consistent with Rust's single-responsibility trait convention
- **`LoadCommand` variants**: `Segment64`, `LoadDylib`, `Unknown` — sufficient to show meaningful detail on real binaries without over-engineering; other command types fall to `Unknown` for now
- **`SegmentCommand64::enumerate` delegates** to `LoadCommand::enumerate` + filter, avoiding a second full parser
- **`macho_slice_offset` extracted first** — it's the shared foundation; building enumerate impls before it would require duplication
- **`--show` removed entirely** — no backward compat shim; subcommand UX supersedes it
- **`parse_show_types` and its 14 tests removed** — clap `ValueEnum` replaces them cleanly

---

## Implementation Notes

- `LoadDylib` `name_offset` is variable (stored as a u32 within the LC, offset from the start of the LC to the C string). Do not assume 24; read and use the actual value.
- `SegmentCommand64::enumerate` depends on `LoadCommand::enumerate` existing — implement Phase 3 fully before Phase 4 step for `SegmentCommand64`.
- `MachOHeader::enumerate` depends on `MachO::header()` accessor — add in Phase 5 before wiring Phase 4.
