//! A library for parsing and analyzing Mach-O binary file headers.
//!
//! This crate provides functionality to read and parse the header of Mach-O files,
//! which is the executable format used by macOS and iOS. It can extract and display
//! information about the file's architecture, CPU type, file type, various flags,
//! and load commands (segments and sections).
//!
//! # Example
//!
//! ```no_run
//! use mor::MachO;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let macho = MachO::from_path("/usr/bin/ls")?;
//! macho.dump();
//! # Ok(())
//! # }
//! ```
//!
//! # Mach-O Structure
//!
//! A Mach-O file consists of:
//! - **Header** (32 bytes): Core metadata about the binary
//! - **Load Commands**: Variable-length structures describing segments, sections, symbols, etc.
//!
//! The header specifies `n_cmds` (number of load commands) and `size_of_cmds` (total bytes),
//! allowing the parser to read all load commands that follow immediately after the header.

mod macho_header;

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

pub use macho_header::MachOHeader;

/// CPU type constants for architecture matching
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CpuType {
    X86 = 0x00000007,
    X86_64 = 0x01000007,
    Arm = 0x0000000c,
    Arm64 = 0x0100000c,
    PowerPC = 0x00000012,
    PowerPC64 = 0x01000012,
}

impl CpuType {
    /// Parse a CPU type from a string (case-insensitive)
    /// e.g., "x86_64", "arm64", "arm", "powerpc"
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "x86" => Some(CpuType::X86),
            "x86_64" | "x86-64" | "amd64" => Some(CpuType::X86_64),
            "arm" => Some(CpuType::Arm),
            "arm64" | "aarch64" => Some(CpuType::Arm64),
            "powerpc" | "ppc" => Some(CpuType::PowerPC),
            "powerpc64" | "ppc64" => Some(CpuType::PowerPC64),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            CpuType::X86 => "x86",
            CpuType::X86_64 => "x86_64",
            CpuType::Arm => "arm",
            CpuType::Arm64 => "arm64",
            CpuType::PowerPC => "powerpc",
            CpuType::PowerPC64 => "powerpc64",
        }
    }
}

/// Represents a parsed Mach-O binary file.
///
/// This struct provides an interface for reading and analyzing Mach-O file headers.
/// It manages the underlying header structure and provides methods for accessing
/// parsed header information.
#[derive(Debug)]
pub struct MachO {
    header: MachOHeader,
}

impl MachO {
    /// Parses a Mach-O file from the specified file path.
    ///
    /// Automatically handles universal (fat) binaries by selecting the requested architecture.
    /// If no architecture is specified, uses the first architecture in the universal binary
    /// or fails if an architecture other than the first is needed.
    ///
    /// # Arguments
    ///
    /// * `path` - The file path to read the Mach-O header from
    /// * `arch` - Optional architecture to extract from a universal binary
    ///
    /// # Returns
    ///
    /// * `Ok(MachO)` - Successfully parsed Mach-O header
    /// * `Err` - If the file cannot be read, is too small, or contains an invalid magic number
    pub fn from_path_with_arch(
        path: &str,
        arch: Option<CpuType>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut file = File::open(path)?;
        let mut header_buffer = [0u8; 4];
        file.read_exact(&mut header_buffer)?;

        let first_magic = u32::from_be_bytes(header_buffer);

        // Check if it's a universal binary
        if first_magic == 0xcafebabe || first_magic == 0xbebafeca {
            // Read number of architectures
            let mut nfat_arch_buf = [0u8; 4];
            file.read_exact(&mut nfat_arch_buf)?;
            let nfat_arch = u32::from_be_bytes(nfat_arch_buf) as usize;

            // Find the requested architecture
            let mut offset = None;
            for i in 0..nfat_arch {
                let mut arch_header = [0u8; 20];
                file.read_exact(&mut arch_header)?;

                let cpu_type = u32::from_be_bytes([
                    arch_header[0],
                    arch_header[1],
                    arch_header[2],
                    arch_header[3],
                ]);
                let arch_offset = u32::from_be_bytes([
                    arch_header[8],
                    arch_header[9],
                    arch_header[10],
                    arch_header[11],
                ]) as u64;

                // If no specific architecture requested, use the first one
                if arch.is_none() && i == 0 {
                    offset = Some(arch_offset);
                    break;
                }

                // If a specific architecture is requested, find it
                if let Some(requested_arch) = arch {
                    if cpu_type == requested_arch as u32 {
                        offset = Some(arch_offset);
                        break;
                    }
                }
            }

            let offset = match offset {
                Some(o) => o,
                None => {
                    return Err(
                        format!("Architecture {:?} not found in universal binary", arch).into(),
                    );
                }
            };

            // Seek to the offset and read the Mach-O header
            file.seek(SeekFrom::Start(offset))?;
        } else {
            // Single architecture binary, reset to the beginning
            file.seek(SeekFrom::Start(0))?;
        }

        // Read the Mach-O header
        let mut buffer = [0u8; 32];
        file.read_exact(&mut buffer)?;

        let magic_number = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
        let cpu_type = u32::from_le_bytes([buffer[4], buffer[5], buffer[6], buffer[7]]);
        let cpu_subtype = u32::from_le_bytes([buffer[8], buffer[9], buffer[10], buffer[11]]);
        let file_type = u32::from_le_bytes([buffer[12], buffer[13], buffer[14], buffer[15]]);
        let n_cmds = u32::from_le_bytes([buffer[16], buffer[17], buffer[18], buffer[19]]);
        let size_of_cmds = u32::from_le_bytes([buffer[20], buffer[21], buffer[22], buffer[23]]);
        let flags = u32::from_le_bytes([buffer[24], buffer[25], buffer[26], buffer[27]]);
        let reserved = u32::from_le_bytes([buffer[28], buffer[29], buffer[30], buffer[31]]);

        let header = MachOHeader::new(
            magic_number,
            cpu_type,
            cpu_subtype,
            file_type,
            n_cmds,
            size_of_cmds,
            flags,
            reserved,
        );

        // Validate that it's actually a Mach-O file
        if header.architecture().is_none() {
            return Err("Not a Mach-O file".into());
        }

        Ok(MachO { header })
    }

    /// Parses a Mach-O file from the specified file path.
    ///
    /// For universal binaries, uses the first architecture.
    /// Use `from_path_with_arch` to specify a particular architecture.
    pub fn from_path(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        Self::from_path_with_arch(path, None)
    }

    /// Prints the parsed Mach-O header information to standard output.
    ///
    /// Displays all header fields in a human-readable format, including:
    /// - Architecture (32-bit or 64-bit)
    /// - Magic number in hexadecimal
    /// - CPU type and subtype
    /// - File type
    /// - Number of load commands and their total size
    /// - Flags with human-readable names
    pub fn dump(&self) {
        self.header.dump();
    }
}
