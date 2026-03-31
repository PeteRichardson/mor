# mor - Mach-O File Analyzer

A Rust library and command-line tool for parsing and analyzing Mach-O binary file headers.

Mach-O is the executable format used by macOS and iOS. This tool provides functionality to inspect the headers and load commands of Mach-O files.

## Features

- Parse Mach-O file headers
- Display header information (magic number, CPU type, architecture, file type)
- List file flags with human-readable descriptions
- List all load commands with canonical LC names (e.g. `LC_MAIN`, `LC_LOAD_DYLIB`)
- Show segments with VM address, size, file offset, and protection flags
- Typed `LoadCommand` enum with parsed fields for `LC_SEGMENT_64` and `LC_LOAD_DYLIB`
- Two-trait architecture: `ParsableItem` (display) and `MachOEnumerable` (file parsing)

## Building

```bash
cargo build --release
```

## Usage

### As a Library

```rust
use mor::{LoadCommand, MachOEnumerable, ParsableItem, SegmentCommand64};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // List all load commands
    for (i, cmd) in LoadCommand::enumerate("/usr/bin/ls", None)? {
        println!("{}: {}", i, cmd.summary());
    }

    // List segments only
    for (i, seg) in SegmentCommand64::enumerate("/usr/bin/ls", None)? {
        println!("{}: {}", i, seg.summary());
    }
    Ok(())
}
```

### As a Command-Line Tool

The `mor` example provides a command-line interface with two subcommands: `dump` and `list`.

#### dump — detailed output

```bash
# Dump all information (headers, commands, segments, sections)
cargo run --example mor -- dump /path/to/binary

# Dump specific types
cargo run --example mor -- dump headers /path/to/binary
cargo run --example mor -- dump segments /path/to/binary
cargo run --example mor -- dump headers commands /path/to/binary
```

#### list — one-line summaries

```bash
# List all load commands (one line each)
cargo run --example mor -- list commands /path/to/binary

# List segments
cargo run --example mor -- list segments /path/to/binary
```

#### Dump Types

| Type | Description |
|------|-------------|
| `headers` | Display the Mach-O header information |
| `commands` | Show all load commands with full detail |
| `segments` | Display LC_SEGMENT_64 load commands |
| `sections` | Display sections (coming soon) |

#### List Types

| Type | Description |
|------|-------------|
| `commands` | One-line summary per load command |
| `segments` | One-line summary per segment |
| `sections` | (coming soon) |
| `symbols` | (coming soon) |

#### Options

- `--arch <ARCH>` - Architecture to extract from universal binary (e.g., x86_64, arm64)
  - Can also be set via the `ARCH` environment variable
  - Defaults to the current machine's architecture

#### Examples

```bash
# Show header information
cargo run --example mor -- dump headers /path/to/binary

# List all load commands with LC names
cargo run --example mor -- list commands /path/to/binary

# Dump commands and segments together
cargo run --example mor -- dump commands segments /path/to/binary

# Extract specific architecture from universal binary
cargo run --example mor -- dump --arch arm64 /path/to/universal_binary

# Use ARCH environment variable
ARCH=arm64 cargo run --example mor -- dump headers /path/to/universal_binary
```

## Universal Binary Support

The tool automatically detects and handles universal (fat) binaries containing multiple architectures. When analyzing a universal binary:

- **By default**, it uses the architecture of the current machine (e.g., ARM64 on Apple Silicon, x86_64 on Intel)
- You can override this with the `--arch` command-line flag or `ARCH` environment variable

### Specifying Architecture

```bash
# Use current machine's architecture (default)
cargo run --example mor -- dump /usr/local/bin/some_universal_binary

# Override with specific architecture
cargo run --example mor -- dump --arch x86_64 /usr/local/bin/some_universal_binary
cargo run --example mor -- dump --arch arm64 /usr/local/bin/some_universal_binary

# Use ARCH environment variable
ARCH=arm64 cargo run --example mor -- dump headers /usr/local/bin/some_universal_binary
```

### Supported Architectures

- `x86`, `amd64`, `x86_64`, `x86-64` - Intel/AMD 32-bit or 64-bit
- `arm`, `aarch64`, `arm64` - ARM 32-bit or 64-bit
- `powerpc`, `ppc`, `powerpc64`, `ppc64` - PowerPCombine multiple types
cargo run --example mor -- /bin/ls -s headers,segments
```

## Architecture

The project consists of:

- **`src/lib.rs`** - Main library interface exposing `MachO` and `lc_name`
- **`src/macho_header.rs`** - Low-level header parsing and field accessors
- **`src/load_commands/`** - Load command parsing (`LC_SEGMENT_64`) and the `lc_name` lookup table
- **`examples/mor.rs`** - Command-line interface with argument parsing

## Mach-O Header Structure

The Mach-O header is a fixed 32-byte structure containing:

- **magic_number** - Identifies file format and byte order
- **cpu_type** - CPU architecture (e.g., x86_64, ARM64)
- **cpu_subtype** - Specific CPU variant
- **file_type** - Type of binary (executable, library, object file, etc.)
- **n_cmds** - Number of load commands following the header
- **size_of_cmds** - Total size of load commands in bytes
- **flags** - Binary flags affecting execution behavior
- **reserved** - Reserved field (64-bit headers only)

## Testing

Run the test suite:

```bash
cargo test
```

Run example-specific tests:

```bash
cargo test --example mor
```

## License

(Add license information here)
