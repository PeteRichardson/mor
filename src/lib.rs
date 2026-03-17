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
use std::io::Read;

pub use macho_header::MachOHeader;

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
    /// Reads the first 32 bytes of the file to extract the Mach-O header and validates
    /// that it contains a valid Mach-O magic number (supporting both 32-bit and 64-bit,
    /// and both big-endian and little-endian formats).
    ///
    /// # Arguments
    ///
    /// * `path` - The file path to read the Mach-O header from
    ///
    /// # Returns
    ///
    /// * `Ok(MachO)` - Successfully parsed Mach-O header
    /// * `Err` - If the file cannot be read, is too small, or contains an invalid magic number
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use mor::MachO;
    /// let macho = MachO::from_path("/bin/ls")?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_path(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut file = File::open(path)?;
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
