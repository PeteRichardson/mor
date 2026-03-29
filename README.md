# mor - Mach-O File Analyzer

A Rust library and command-line tool for parsing and analyzing Mach-O binary file headers.

Mach-O is the executable format used by macOS and iOS. This tool provides functionality to inspect the headers and load commands of Mach-O files.

## Features

- Parse Mach-O file headers
- Display header information (magic number, CPU type, architecture, file type)
- List file flags with human-readable descriptions
- List all load commands with canonical LC names (e.g. `LC_MAIN`, `LC_LOAD_DYLIB`)
- Show segments with VM address, size, file offset, and protection flags
- Flexible output control with easy-to-use aliases

## Building

```bash
cargo build --release
```

## Usage

### As a Library

```rust
use mor::MachO;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let macho = MachO::from_path("/usr/bin/ls")?;
    macho.dump();
    Ok(())
}
```

### As a Command-Line Tool

The `mor` example provides a command-line interface:

```bash
cargo run --example mor -- /usr/bin/ls --show headers
```

#### Options

- `-s, --show <TYPES>` - Comma-separated list of information types to display
- `--arch <ARCH>` - Architecture to extract from universal binary (e.g., x86_64, arm64)
  - Can also be set via the `ARCH` environment variable

#### Show Types and Aliases

| Type | Aliases | Description |
|------|---------|-------------|
| `headers` | `h`, `head`, `headers` | Display the Mach-O header information |
| `commands` | `c`, `cmd`, `cmds`, `commands` | List all load commands with their LC names |
| `segments` | `s`, `seg`, `segments` | Display LC_SEGMENT_64 load commands |
| `sections` | `sec`, `section`, `sections` | Display sections (coming soon) |

#### Group Aliases

| Alias | Expands To | Description |
|-------|-----------|-------------|
| `all` | headers, commands, segments, sections | Show all available information |
| `l` | commands, segments, sections | Show linker-related information |

#### Examples

```bash
# Show header information
cargo run --example mor -- /path/to/binary --show headers
cargo run --example mor -- /path/to/binary -s h

# List all load commands with LC names
cargo run --example mor -- /path/to/binary --show commands
cargo run --example mor -- /path/to/binary -s c

# Show all information
cargo run --example mor -- /path/to/binary -s all

# Show linker-related info (commands, segments, and sections)
cargo run --example mor -- /path/to/binary -s l

# Extract specific architecture from universal binary
cargo run --example mor -- /path/to/universal_binary --arch arm64
cargo run --example mor -- /path/to/universal_binary --arch x86_64

# Use ARCH environment variable
ARCH=arm64 cargo run --example mor -- /path/to/universal_binary --show headers
```

## Universal Binary Support

The tool automatically detects and handles universal (fat) binaries containing multiple architectures. When analyzing a universal binary:

- **By default**, it uses the architecture of the current machine (e.g., ARM64 on Apple Silicon, x86_64 on Intel)
- You can override this with the `--arch` command-line flag or `ARCH` environment variable

### Specifying Architecture

```bash
# Use current machine's architecture (default)
cargo run --example mor -- /usr/local/bin/some_universal_binary --show headers

# Override with specific architecture
cargo run --example mor -- /usr/local/bin/some_universal_binary --arch x86_64
cargo run --example mor -- /usr/local/bin/some_universal_binary --arch arm64

# Use ARCH environment variable
ARCH=arm64 cargo run --example mor -- /usr/local/bin/some_universal_binary --show headers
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
