# mor

> _Inspect the headers and load commands of Mach-O binaries from Rust or the command line._

`mor` is a Rust library and a small command-line tool that read Mach-O files, the
executable format of macOS and iOS. It shows the Mach-O header, every load command
with its canonical `LC_*` name, and the segments with their addresses and
protections. It also selects one slice of a universal (fat) binary. It is
similar to `otool -h -l`, but the output is shorter, and the parser is a library
that you can use in your own Rust tools. The parser has no third-party
dependencies. At this time it parses only some load commands in full, and it
does not show sections or symbols.

<!-- 🖊 TODO: Set project status — delete the others:
> **Status:** Active development — APIs and CLI flags may change between minor versions.
> **Status:** Experimental / proof-of-concept — use at your own risk.
-->

---

## Table of Contents

- [Features](#features)
- [Prerequisites](#prerequisites)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [Usage](#usage)
- [Examples](#examples)
- [Library Usage](#library-usage)
- [Universal Binaries](#universal-binaries)
- [Known Limitations](#known-limitations)
- [Development](#development)
- [License](#license)

---

## Features

- **Header decoding** — magic, CPU type and subtype (for example `ARM64 (ARMv8.1)`,
  `x86_64 (Haswell)`), file type (`MH_EXECUTE`, …), command count and size, and
  the flags by name (`NOUNDEFS DYLDLINK TWOLEVEL PIE`).
- **Load commands by name** — every command ID in XNU's `loader.h` maps to its
  `LC_*` name, including the dyld commands with the high bit set
  (`LC_MAIN`, `LC_DYLD_CHAINED_FIXUPS`, …).
- **Segments** — name, VM address range, file offset and size, and the max and
  initial protections as `rwx` strings.
- **Universal binaries** — selects a slice by `--arch` or `ARCH`, or uses the
  architecture of the host machine.
- **Two output styles** — `list` gives one line for each item; `dump` gives the
  full detail.
- **Library first** — all parsing is in the `mor` crate. The CLI is a thin
  example on top of it.

---

## Prerequisites

- **Rust** 1.85 or later (the crate uses `edition = "2024"`).
- Mach-O files to read. The tool builds on any platform, but Mach-O binaries
  are usually on macOS.

---

## Installation

The CLI is a Cargo example, not a `[[bin]]` target, so `cargo install` does not
install it. Build it from source:

```sh
git clone https://github.com/PeteRichardson/mor.git
cd mor
cargo build --release --example mor
# Binary: ./target/release/examples/mor
```

To use the library in another project, add it as a Git dependency:

```toml
[dependencies]
mor = { git = "https://github.com/PeteRichardson/mor.git" }
```

---

## Quick Start

<!-- 🖊 TODO: Add a screenshot or GIF of `mor list commands /bin/ls` here.
<p align="center">
  <img src="docs/images/demo.gif" alt="mor demo" width="700">
</p>
-->

```sh
cargo run --example mor -- dump headers /bin/ls
```

Output on an Apple Silicon Mac:

```
Mach-O header information:
Magic:	64-bit Mach-O [0xfeedfacf]
CPU:	ARM64 (ARMv8.1)
Type:	MH_EXECUTE [0x02]
Cmds:	20
Size:	1712
Flags:	0x00200085 (NOUNDEFS DYLDLINK TWOLEVEL PIE)
```

---

## Usage

```
Usage: mor [OPTIONS] <COMMAND>

Commands:
  dump  Dump detailed information about Mach-O structures
  list  List one-line summaries of Mach-O structures
  help  Print this message or the help of the given subcommand(s)

Options:
      --arch <ARCH>  Architecture to extract from universal binary (x86_64, arm64, etc.)
                     Can also be set via ARCH environment variable
                     Defaults to the current machine's architecture
  -h, --help         Print help
```

### `mor dump [TYPES...] FILE`

Prints full detail. The last argument is always the file. If you give no types,
`dump` prints all of them. Type names are lowercase.

| Type | Output |
|------|--------|
| `headers` | The Mach-O header |
| `commands` | Each load command, with full detail |
| `segments` | Each `LC_SEGMENT_64` command |
| `sections` | Not implemented yet |

### `mor list TYPE FILE`

Prints one line for each item. You must give exactly one type.

| Type | Output |
|------|--------|
| `commands` | Index, `LC_*` name, and a short summary |
| `segments` | Index, segment name, VM range, and initial protection |
| `sections` | Not implemented yet |
| `symbols` | Not implemented yet |

### Options

| Option | Environment variable | Default |
|--------|----------------------|---------|
| `--arch <ARCH>` | `ARCH` | Architecture of the host machine |

`--arch` is global, so you can put it before or after the subcommand.

---

## Examples

The examples use `mor` for the built binary. With Cargo, use
`cargo run --example mor --` in its place.

### List the load commands

```sh
mor list commands /bin/ls
```

```
  0: LC_SEGMENT_64: __PAGEZERO
  1: LC_SEGMENT_64: __TEXT
  2: LC_SEGMENT_64: __DATA_CONST
  3: LC_SEGMENT_64: __DATA
  4: LC_SEGMENT_64: __LINKEDIT
  5: LC_DYLD_CHAINED_FIXUPS (0x80000034, size: 16)
  6: LC_DYLD_EXPORTS_TRIE (0x80000033, size: 16)
  7: LC_SYMTAB (0x2, size: 24)
  ...
```

### List the segments

```sh
mor list segments /bin/ls
```

```
  0: __PAGEZERO       0x0..+0x100000000  ---
  1: __TEXT           0x100000000..+0x8000  r-x
  2: __DATA_CONST     0x100008000..+0x4000  rw-
  3: __DATA           0x10000c000..+0x4000  rw-
  4: __LINKEDIT       0x100010000..+0x8000  r--
```

### Dump more than one type

```sh
mor dump headers commands /bin/ls
```

### Dump everything

```sh
mor dump /bin/ls
```

### Read the x86_64 slice of a universal binary

```sh
mor --arch x86_64 dump headers /bin/ls
ARCH=x86_64 mor dump headers /bin/ls
```

```
Mach-O header information:
Magic:	64-bit Mach-O [0xfeedfacf]
CPU:	x86_64 (Haswell)
Type:	MH_EXECUTE [0x02]
Cmds:	18
...
```

---

## Library Usage

Each Mach-O item type implements two traits:

- `MachOEnumerable` — `enumerate(path, arch)` reads all items of that type from
  a file and returns `(index, item)` pairs.
- `ParsableItem` — `summary()` returns one line (as `list` uses), and `detail()`
  prints the full output (as `dump` uses).

```rust
use mor::{CpuType, LoadCommand, MachOEnumerable, ParsableItem, SegmentCommand64};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // All load commands, from the first slice of a universal binary
    for (i, cmd) in LoadCommand::enumerate("/bin/ls", None)? {
        println!("{i}: {}", cmd.summary());
    }

    // Only the segments, from the arm64 slice
    for (i, seg) in SegmentCommand64::enumerate("/bin/ls", CpuType::from_str("arm64"))? {
        println!("{i}: {}", seg.summary());
    }
    Ok(())
}
```

Public items:

| Item | Purpose |
|------|---------|
| `MachO` | `from_path` / `from_path_with_arch` read the header; `dump()` prints it |
| `MachOHeader` | Header fields with readable accessors and flag tests |
| `LoadCommand` | Enum: `Segment64`, `LoadDylib { path, timestamp, current_version, compat_version }`, `Unknown { cmd, cmdsize }` |
| `SegmentCommand64` | A parsed `LC_SEGMENT_64` command |
| `CpuType` | Supported architectures; `from_str` accepts aliases such as `aarch64` and `amd64` |
| `lc_name(cmd)` / `LC_COMMANDS` | Map a load command ID to its `LC_*` name |
| `macho_slice_offset(path, arch)` | File offset of the selected slice in a universal binary |

Build the API documentation with `cargo doc --open`.

For the design, see [docs/design.md](docs/design.md).

---

## Universal Binaries

`mor` finds universal (fat) binaries from their magic number (`0xcafebabe`) and
reads one slice:

- **CLI:** the `--arch` value, then the `ARCH` variable, then the architecture
  of the host machine.
- **Library:** the `arch` argument. If it is `None`, the library uses the
  **first** slice. This is different from the CLI.

Accepted architecture names (case is not important):

| Name | Architecture |
|------|--------------|
| `x86` | 32-bit Intel |
| `x86_64`, `x86-64`, `amd64` | 64-bit Intel/AMD |
| `arm` | 32-bit ARM |
| `arm64`, `aarch64` | 64-bit ARM (this also selects `arm64e` slices) |
| `powerpc`, `ppc` | 32-bit PowerPC |
| `powerpc64`, `ppc64` | 64-bit PowerPC |

---

## Known Limitations

- **Sections and symbols** — `dump sections`, `list sections` and
  `list symbols` print "not yet implemented".
- **Few load commands are parsed in full** — only `LC_SEGMENT_64` and
  `LC_LOAD_DYLIB`. All other commands show their name, ID and size only.
- **No 32-bit segments** — `LC_SEGMENT` (32-bit) is not parsed.
- **Little-endian only** — the header and load commands are read as
  little-endian. Big-endian Mach-O files (for example, old PowerPC binaries)
  do not parse correctly.
- **No 64-bit fat headers** — universal binaries that use `fat_arch_64`
  (`0xcafebabf`) are not recognized.
- **CLI is not installable** — the CLI is a Cargo example, so you cannot
  install it with `cargo install`.
- **`dump` argument order** — the file must be the last argument. A type after
  the file is read as the file name.

<!-- 🖊 TODO: Review and expand — inferred from the source code. -->

---

## Development

```sh
cargo build --all-targets   # library, example and tests
cargo test                  # library, integration and example tests
cargo test --example mor    # CLI argument-parsing tests only
cargo clippy --all-targets
```

`clap` is a dev-dependency because only the example uses it. The library has no
dependencies.

<!-- 🖊 TODO: Add CONTRIBUTING.md or a short contribution policy, if you want contributions. -->

---

## License

Licensed under the **MIT License**. See [LICENSE](LICENSE) for details.
