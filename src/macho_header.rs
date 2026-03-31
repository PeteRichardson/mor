//! Mach-O header parsing and field accessors.
//!
//! This module defines the `MachOHeader` structure which represents the parsed header
//! of a Mach-O binary file. It provides methods to access individual header fields,
//! convert numeric values to human-readable names, and format header information for display.
//!
//! The Mach-O header is a fixed-size structure (32 bytes) that appears at the beginning
//! of every Mach-O file. It contains metadata about the binary including architecture,
//! file type, load command information, and various flags.

/// Represents the parsed header of a Mach-O binary file.
///
/// The header contains 8 fields that provide essential information about a Mach-O binary:
/// - `magic_number`: Identifies the file as Mach-O and its endianness/bitness
/// - `cpu_type`: The CPU architecture (e.g., x86_64, ARM64)
/// - `cpu_subtype`: The specific CPU subtype/variant
/// - `file_type`: The kind of file (executable, library, object file, etc.)
/// - `n_cmds`: The number of load commands following the header
/// - `size_of_cmds`: The total size of all load commands in bytes
/// - `flags`: Various binary flags affecting execution
/// - `reserved`: Reserved field (only used in 64-bit headers)
///
/// # Example
///
/// ```
/// # use mor::MachOHeader;
/// let header = MachOHeader::new(
///     0xcffaedfe,  // 64-bit little-endian magic
///     0x0100000c,  // ARM64 CPU
///     0x00000001,  // ARMv8 subtype
///     0x02,        // MH_EXECUTE
///     23,          // 23 load commands
///     1864,        // 1864 bytes of commands
///     0x00218085,  // various flags
///     0            // reserved
/// );
/// assert_eq!(header.cpu_type_name(), "ARM64");
/// assert_eq!(header.cpu_subtype_name(), "ARMv8");
/// assert_eq!(header.file_type_name(), "MH_EXECUTE");
/// ```
#[derive(Debug, Clone)]
pub struct MachOHeader {
    magic_number: u32,
    cpu_type: u32,
    cpu_subtype: u32,
    file_type: u32,
    n_cmds: u32,
    size_of_cmds: u32,
    flags: u32,
    reserved: u32,
}

impl MachOHeader {
    /// Creates a new MachOHeader with all fields specified.
    ///
    /// # Arguments
    ///
    /// * `magic_number` - The magic number identifying the file format and byte order
    /// * `cpu_type` - The CPU architecture (e.g., 0x0100000c for ARM64)
    /// * `cpu_subtype` - The CPU variant/subtype
    /// * `file_type` - The type of Mach-O file (e.g., 0x02 for executable)
    /// * `n_cmds` - The number of load commands
    /// * `size_of_cmds` - The total size of load commands in bytes
    /// * `flags` - Binary flags
    /// * `reserved` - Reserved field (used in 64-bit headers only)
    pub fn new(
        magic_number: u32,
        cpu_type: u32,
        cpu_subtype: u32,
        file_type: u32,
        n_cmds: u32,
        size_of_cmds: u32,
        flags: u32,
        reserved: u32,
    ) -> Self {
        MachOHeader {
            magic_number,
            cpu_type,
            cpu_subtype,
            file_type,
            n_cmds,
            size_of_cmds,
            flags,
            reserved,
        }
    }

    /// Returns the magic number identifying this Mach-O file's format and byte order.
    ///
    /// Valid values are:
    /// - `0xfeedface` - 32-bit big-endian
    /// - `0xcefaedfe` - 32-bit little-endian
    /// - `0xfeedfacf` - 64-bit big-endian
    /// - `0xcffaedfe` - 64-bit little-endian
    pub fn magic_number(&self) -> u32 {
        self.magic_number
    }

    /// Returns the raw CPU type value from this header.
    pub fn cpu_type(&self) -> u32 {
        self.cpu_type
    }

    /// Returns the raw CPU subtype value from this header.
    pub fn cpu_subtype(&self) -> u32 {
        self.cpu_subtype
    }

    /// Returns the raw file type value from this header.
    pub fn file_type(&self) -> u32 {
        self.file_type
    }

    /// Returns the number of load commands that follow this header.
    pub fn n_cmds(&self) -> u32 {
        self.n_cmds
    }

    /// Returns the total size of all load commands in bytes.
    pub fn size_of_cmds(&self) -> u32 {
        self.size_of_cmds
    }

    /// Returns the raw flags value from this header.
    pub fn flags(&self) -> u32 {
        self.flags
    }

    /// Returns the reserved field (used only in 64-bit Mach-O headers).
    pub fn reserved(&self) -> u32 {
        self.reserved
    }

    /// Returns a human-readable name for the CPU type.
    ///
    /// Returns values like "ARM64", "x86_64", "ARM", "i386", "PowerPC", or "Unknown".
    pub fn cpu_type_name(&self) -> &'static str {
        match self.cpu_type {
            0x00000006 => "PowerPC",
            0x00000007 => "i386",
            0x01000007 => "x86_64",
            0x0000000c => "ARM",
            0x0100000c => "ARM64",
            0x00000012 => "PowerPC",
            0x01000012 => "PowerPC64",
            _ => "Unknown",
        }
    }

    /// Returns a human-readable name for the CPU subtype.
    ///
    /// The mapping is CPU-type dependent. For example:
    /// - ARM64: "ARMv8", "ARMv8.1", "ARMv8.2", etc.
    /// - ARM: "ARMv4t", "ARMv6", "ARMv7", etc.
    /// - x86_64: "All", "Haswell"
    /// - i386: "All", "i486", "i486SX", "Pentium"
    pub fn cpu_subtype_name(&self) -> &'static str {
        match self.cpu_type {
            0x0100000c => {
                // ARM64 subtypes
                match self.cpu_subtype & 0xffffff {
                    0x00000000 => "ARMv8",
                    0x00000001 => "ARMv8",
                    0x00000002 => "ARMv8.1",
                    0x00000003 => "ARMv8.2",
                    0x00000004 => "ARMv8.3",
                    0x00000005 => "ARMv8.4",
                    0x00000006 => "ARMv8.5",
                    _ => "Unknown",
                }
            }
            0x0000000c => {
                // ARM subtypes
                match self.cpu_subtype & 0xffffff {
                    0x00000000 => "All",
                    0x00000001 => "ARMv4t",
                    0x00000002 => "ARMv6",
                    0x00000003 => "ARMv5",
                    0x00000004 => "ARMv5E",
                    0x00000005 => "XScale",
                    0x00000006 => "ARMv6K",
                    0x00000007 => "ARMv7",
                    0x00000008 => "ARMv7s",
                    0x00000009 => "ARMv7k",
                    _ => "Unknown",
                }
            }
            0x01000007 => {
                // x86_64 subtypes
                match self.cpu_subtype & 0xffffff {
                    0x00000000 => "All",
                    0x00000003 => "Haswell",
                    _ => "Unknown",
                }
            }
            0x00000007 => {
                // i386 subtypes
                match self.cpu_subtype & 0xffffff {
                    0x00000000 => "All",
                    0x00000003 => "i486",
                    0x00000004 => "i486SX",
                    0x00000005 => "Pentium",
                    _ => "Unknown",
                }
            }
            0x00000006 | 0x01000012 => {
                // PowerPC subtypes
                match self.cpu_subtype & 0xffffff {
                    0x00000000 => "All",
                    _ => "Unknown",
                }
            }
            _ => "Unknown",
        }
    }

    /// Returns a human-readable name for the file type.
    ///
    /// Returns values like "MH_OBJECT", "MH_EXECUTE", "MH_DYLIB", etc.
    pub fn file_type_name(&self) -> &'static str {
        match self.file_type {
            0x01 => "MH_OBJECT",
            0x02 => "MH_EXECUTE",
            0x06 => "MH_DYLIB",
            0x07 => "MH_DYLINKER",
            0x08 => "MH_BUNDLE",
            0x0a => "MH_DSYMUTIL",
            0x0b => "MH_KEXT_BUNDLE",
            0x0c => "MH_FILESET",
            _ => "Unknown",
        }
    }

    /// Checks if the `NOUNDEFS` flag is set.
    ///
    /// When set, this flag indicates the binary has no undefined references.
    pub fn flag_noundefs(&self) -> bool {
        (self.flags & 0x0001) != 0
    }

    /// Checks if the `DYLDLINK` flag is set.
    ///
    /// When set, this flag indicates the binary requires dynamic linking.
    pub fn flag_dyldlink(&self) -> bool {
        (self.flags & 0x0004) != 0
    }

    /// Checks if the `TWOLEVEL` flag is set.
    ///
    /// When set, this flag indicates two-level symbol namespace binding.
    pub fn flag_twolevel(&self) -> bool {
        (self.flags & 0x0080) != 0
    }

    /// Checks if the `PIE` (Position Independent Executable) flag is set.
    ///
    /// When set, the executable is position independent.
    pub fn flag_pie(&self) -> bool {
        (self.flags & 0x200000) != 0
    }

    /// Checks if the `WEAK_DEFINES` flag is set.
    ///
    /// When set, the binary has weak symbol definitions.
    pub fn flag_weak_defines(&self) -> bool {
        (self.flags & 0x8000) != 0
    }

    /// Checks if the `BINDS_TO_WEAK` flag is set.
    ///
    /// When set, the binary binds to at least one weak symbol.
    pub fn flag_binds_to_weak(&self) -> bool {
        (self.flags & 0x10000) != 0
    }

    /// Returns a space-separated string of all set flags.
    ///
    /// Returns a human-readable list of active flags like "NOUNDEFS DYLDLINK TWOLEVEL",
    /// or "NONE" if no flags are set.
    pub fn flags_string(&self) -> String {
        let mut flags_set = Vec::new();

        if self.flag_noundefs() {
            flags_set.push("NOUNDEFS");
        }
        if self.flag_dyldlink() {
            flags_set.push("DYLDLINK");
        }
        if self.flag_twolevel() {
            flags_set.push("TWOLEVEL");
        }
        if self.flag_weak_defines() {
            flags_set.push("WEAK_DEFINES");
        }
        if self.flag_binds_to_weak() {
            flags_set.push("BINDS_TO_WEAK");
        }
        if self.flag_pie() {
            flags_set.push("PIE");
        }

        if flags_set.is_empty() {
            "NONE".to_string()
        } else {
            flags_set.join(" ")
        }
    }
    /// Checks if the magic number indicates a 32-bit Mach-O file.
    fn is_macho_32bit(&self) -> bool {
        matches!(self.magic_number, 0xfeedface | 0xcefaedfe)
    }

    /// Checks if the magic number indicates a 64-bit Mach-O file.
    fn is_macho_64bit(&self) -> bool {
        matches!(self.magic_number, 0xfeedfacf | 0xcffaedfe)
    }

    /// Returns the architecture string ("32-bit" or "64-bit") if the header is valid.
    ///
    /// Returns `None` if the magic number is invalid.
    pub fn architecture(&self) -> Option<&'static str> {
        if self.is_macho_32bit() {
            Some("32-bit")
        } else if self.is_macho_64bit() {
            Some("64-bit")
        } else {
            None
        }
    }

    /// Prints the Mach-O header information to standard output.
    ///
    /// Displays all header fields in a formatted, human-readable layout.
    /// Panics if the magic number is invalid (should not happen after successful parsing).
    pub fn dump(&self) {
        let arch = self
            .architecture()
            .expect("Should have validated magic number");
        println!(
            "Mach-O header information:\nMagic:\t{} Mach-O [0x{:08x}]\nCPU:\t{} ({})\nType:\t{} [0x{:02x}]\nCmds:\t{}\nSize:\t{}\nFlags:\t0x{:08x} ({})",
            arch,
            self.magic_number(),
            self.cpu_type_name(),
            self.cpu_subtype_name(),
            self.file_type_name(),
            self.file_type(),
            self.n_cmds(),
            self.size_of_cmds(),
            self.flags(),
            self.flags_string()
        );
    }
}

use crate::traits::{MachOEnumerable, ParsableItem};
use crate::{CpuType, MachO};

impl ParsableItem for MachOHeader {
    fn summary(&self) -> String {
        format!(
            "{} {}, {} commands",
            self.cpu_type_name(),
            self.file_type_name(),
            self.n_cmds(),
        )
    }

    fn detail(&self) {
        self.dump();
    }
}

impl MachOEnumerable for MachOHeader {
    fn enumerate(
        path: &str,
        arch: Option<CpuType>,
    ) -> Result<Vec<(usize, Self)>, Box<dyn std::error::Error>> {
        let macho = MachO::from_path_with_arch(path, arch)?;
        Ok(vec![(0, macho.header().clone())])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_macho_header_creation() {
        let header = MachOHeader::new(0xfeedface, 0x00000007, 0x00000003, 0x00000001, 0, 0, 0, 0);
        assert_eq!(header.magic_number(), 0xfeedface);
        assert_eq!(header.cpu_type(), 0x00000007);
        assert_eq!(header.cpu_subtype(), 0x00000003);
        assert_eq!(header.file_type(), 0x00000001);
    }

    #[test]
    fn test_32bit_big_endian_macho() {
        let header = MachOHeader::new(0xfeedface, 0x00000007, 0, 0, 0, 0, 0, 0);
        assert_eq!(header.architecture(), Some("32-bit"));
    }

    #[test]
    fn test_32bit_little_endian_macho() {
        let header = MachOHeader::new(0xcefaedfe, 0x00000007, 0, 0, 0, 0, 0, 0);
        assert_eq!(header.architecture(), Some("32-bit"));
    }

    #[test]
    fn test_64bit_big_endian_macho() {
        let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0, 0);
        assert_eq!(header.architecture(), Some("64-bit"));
    }

    #[test]
    fn test_64bit_little_endian_macho() {
        let header = MachOHeader::new(0xcffaedfe, 0x00000012, 0, 0, 0, 0, 0, 0);
        assert_eq!(header.architecture(), Some("64-bit"));
    }

    #[test]
    fn test_invalid_magic_number() {
        let header = MachOHeader::new(0xdeadbeef, 0x00000007, 0, 0, 0, 0, 0, 0);
        assert_eq!(header.architecture(), None);
    }

    #[test]
    fn test_zero_magic_number() {
        let header = MachOHeader::new(0x00000000, 0x00000007, 0, 0, 0, 0, 0, 0);
        assert_eq!(header.architecture(), None);
    }

    #[test]
    fn test_cpu_type_i386() {
        let header = MachOHeader::new(0xfeedface, 0x00000007, 0, 0, 0, 0, 0, 0);
        assert_eq!(header.cpu_type_name(), "i386");
    }

    #[test]
    fn test_cpu_type_x86_64() {
        let header = MachOHeader::new(0xfeedfacf, 0x01000007, 0, 0, 0, 0, 0, 0);
        assert_eq!(header.cpu_type_name(), "x86_64");
    }

    #[test]
    fn test_cpu_type_x86_64_subtype() {
        let header = MachOHeader::new(0xfeedfacf, 0x01000007, 0x00000000, 0x02, 0, 0, 0, 0);
        assert_eq!(header.cpu_type_name(), "x86_64");
        assert_eq!(header.cpu_subtype_name(), "All");
    }

    #[test]
    fn test_cpu_type_x86_64_haswell() {
        let header = MachOHeader::new(0xfeedfacf, 0x01000007, 0x00000003, 0x02, 0, 0, 0, 0);
        assert_eq!(header.cpu_type_name(), "x86_64");
        assert_eq!(header.cpu_subtype_name(), "Haswell");
    }

    #[test]
    fn test_cpu_type_arm() {
        let header = MachOHeader::new(0xfeedface, 0x0000000c, 0, 0, 0, 0, 0, 0);
        assert_eq!(header.cpu_type_name(), "ARM");
    }

    #[test]
    fn test_cpu_type_arm64() {
        let header = MachOHeader::new(0xfeedfacf, 0x0100000c, 0, 0, 0, 0, 0, 0);
        assert_eq!(header.cpu_type_name(), "ARM64");
    }

    #[test]
    fn test_cpu_type_unknown() {
        let header = MachOHeader::new(0xfeedface, 0xffffffff, 0, 0, 0, 0, 0, 0);
        assert_eq!(header.cpu_type_name(), "Unknown");
    }

    #[test]
    fn test_file_type_object() {
        let header = MachOHeader::new(0xfeedface, 0x00000007, 0, 0x01, 0, 0, 0, 0);
        assert_eq!(header.file_type_name(), "MH_OBJECT");
    }

    #[test]
    fn test_file_type_execute() {
        let header = MachOHeader::new(0xfeedfacf, 0x01000007, 0, 0x02, 0, 0, 0, 0);
        assert_eq!(header.file_type_name(), "MH_EXECUTE");
    }

    #[test]
    fn test_file_type_dylib() {
        let header = MachOHeader::new(0xfeedfacf, 0x01000007, 0, 0x06, 0, 0, 0, 0);
        assert_eq!(header.file_type_name(), "MH_DYLIB");
    }

    #[test]
    fn test_flags_dyldlink() {
        let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00000004, 0);
        assert!(header.flag_dyldlink());
        assert!(!header.flag_noundefs());
    }

    #[test]
    fn test_flags_twolevel() {
        let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00000080, 0);
        assert!(header.flag_twolevel());
    }

    #[test]
    fn test_flags_pie() {
        let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00200000, 0);
        assert!(header.flag_pie());
    }

    #[test]
    fn test_flag_weak_defines() {
        let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00008000, 0);
        assert!(header.flag_weak_defines());
    }

    #[test]
    fn test_flag_binds_to_weak() {
        let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00010000, 0);
        assert!(header.flag_binds_to_weak());
    }

    #[test]
    fn test_flags_string_none() {
        let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00000000, 0);
        assert_eq!(header.flags_string(), "NONE");
    }

    #[test]
    fn test_flags_string_single() {
        let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00000004, 0);
        assert_eq!(header.flags_string(), "DYLDLINK");
    }

    #[test]
    fn test_flags_string_multiple() {
        let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00218085, 0);
        let flags_str = header.flags_string();
        assert!(flags_str.contains("NOUNDEFS"));
        assert!(flags_str.contains("DYLDLINK"));
        assert!(flags_str.contains("TWOLEVEL"));
        assert!(flags_str.contains("WEAK_DEFINES"));
        assert!(flags_str.contains("BINDS_TO_WEAK"));
        assert!(flags_str.contains("PIE"));
    }
}
