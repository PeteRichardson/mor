#[derive(Debug)]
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
    /// Creates a new MachOHeader with all fields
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

    /// Returns the magic number of this Mach-O header
    pub fn magic_number(&self) -> u32 {
        self.magic_number
    }

    /// Returns the CPU type of this Mach-O header
    pub fn cpu_type(&self) -> u32 {
        self.cpu_type
    }

    /// Returns the CPU subtype of this Mach-O header
    pub fn cpu_subtype(&self) -> u32 {
        self.cpu_subtype
    }

    /// Returns the file type of this Mach-O header
    pub fn file_type(&self) -> u32 {
        self.file_type
    }

    /// Returns the number of load commands
    pub fn n_cmds(&self) -> u32 {
        self.n_cmds
    }

    /// Returns the total size of load commands (in bytes)
    pub fn size_of_cmds(&self) -> u32 {
        self.size_of_cmds
    }

    /// Returns the flags
    pub fn flags(&self) -> u32 {
        self.flags
    }

    /// Returns the reserved field (64-bit only)
    pub fn reserved(&self) -> u32 {
        self.reserved
    }

    /// Returns a human-readable CPU type name
    pub fn cpu_type_name(&self) -> &'static str {
        match self.cpu_type {
            0x00000006 => "PowerPC",
            0x00000007 => "i386",
            0x00000012 => "x86_64",
            0x0000000c => "ARM",
            0x0100000c => "ARM64",
            _ => "Unknown",
        }
    }

    /// Returns a human-readable CPU subtype name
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
            0x00000012 => {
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
            _ => "Unknown",
        }
    }

    /// Returns a human-readable file type name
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

    /// Returns a boolean indicating if the MH_NOUNDEFS flag is set
    pub fn flag_noundefs(&self) -> bool {
        (self.flags & 0x0001) != 0
    }

    /// Returns a boolean indicating if the MH_DYLDLINK flag is set
    pub fn flag_dyldlink(&self) -> bool {
        (self.flags & 0x0004) != 0
    }

    /// Returns a boolean indicating if the MH_TWOLEVEL flag is set
    pub fn flag_twolevel(&self) -> bool {
        (self.flags & 0x0080) != 0
    }

    /// Returns a boolean indicating if the MH_PIE flag is set
    pub fn flag_pie(&self) -> bool {
        (self.flags & 0x200000) != 0
    }

    /// Returns a boolean indicating if the MH_WEAK_DEFINES flag is set
    pub fn flag_weak_defines(&self) -> bool {
        (self.flags & 0x8000) != 0
    }

    /// Returns a boolean indicating if the MH_BINDS_TO_WEAK flag is set
    pub fn flag_binds_to_weak(&self) -> bool {
        (self.flags & 0x10000) != 0
    }

    /// Returns a string of all set flags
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
    /// Determines if the magic number is valid for a 32-bit Mach-O file
    fn is_macho_32bit(&self) -> bool {
        matches!(self.magic_number, 0xfeedface | 0xcefaedfe)
    }

    /// Determines if the magic number is valid for a 64-bit Mach-O file
    fn is_macho_64bit(&self) -> bool {
        matches!(self.magic_number, 0xfeedfacf | 0xcffaedfe)
    }

    /// Returns the architecture string if valid, or None if invalid
    pub fn architecture(&self) -> Option<&'static str> {
        if self.is_macho_32bit() {
            Some("32-bit")
        } else if self.is_macho_64bit() {
            Some("64-bit")
        } else {
            None
        }
    }

    /// Dumps the Mach-O header information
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
        let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0, 0);
        assert_eq!(header.cpu_type_name(), "x86_64");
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
        let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0x02, 0, 0, 0, 0);
        assert_eq!(header.file_type_name(), "MH_EXECUTE");
    }

    #[test]
    fn test_file_type_dylib() {
        let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0x06, 0, 0, 0, 0);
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
