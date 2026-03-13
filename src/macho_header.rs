#[derive(Debug)]
pub struct MachOHeader {
    magic_number: u32,
    cpu_type: u32,
}

impl MachOHeader {
    /// Creates a new MachOHeader with the given magic number and CPU type
    pub fn new(magic_number: u32, cpu_type: u32) -> Self {
        MachOHeader {
            magic_number,
            cpu_type,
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
            "Mach-O header information:\nMagic:\t {} Mach-O [0x{:08x}]\nCPU:\t {} [0x{:08x}]",
            arch,
            self.magic_number(),
            self.cpu_type_name(),
            self.cpu_type()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_macho_header_creation() {
        let header = MachOHeader::new(0xfeedface, 0x00000007);
        assert_eq!(header.magic_number(), 0xfeedface);
        assert_eq!(header.cpu_type(), 0x00000007);
    }

    #[test]
    fn test_32bit_big_endian_macho() {
        let header = MachOHeader::new(0xfeedface, 0x00000007);
        assert_eq!(header.architecture(), Some("32-bit"));
    }

    #[test]
    fn test_32bit_little_endian_macho() {
        let header = MachOHeader::new(0xcefaedfe, 0x00000007);
        assert_eq!(header.architecture(), Some("32-bit"));
    }

    #[test]
    fn test_64bit_big_endian_macho() {
        let header = MachOHeader::new(0xfeedfacf, 0x00000012);
        assert_eq!(header.architecture(), Some("64-bit"));
    }

    #[test]
    fn test_64bit_little_endian_macho() {
        let header = MachOHeader::new(0xcffaedfe, 0x00000012);
        assert_eq!(header.architecture(), Some("64-bit"));
    }

    #[test]
    fn test_invalid_magic_number() {
        let header = MachOHeader::new(0xdeadbeef, 0x00000007);
        assert_eq!(header.architecture(), None);
    }

    #[test]
    fn test_zero_magic_number() {
        let header = MachOHeader::new(0x00000000, 0x00000007);
        assert_eq!(header.architecture(), None);
    }

    #[test]
    fn test_cpu_type_i386() {
        let header = MachOHeader::new(0xfeedface, 0x00000007);
        assert_eq!(header.cpu_type_name(), "i386");
    }

    #[test]
    fn test_cpu_type_x86_64() {
        let header = MachOHeader::new(0xfeedfacf, 0x00000012);
        assert_eq!(header.cpu_type_name(), "x86_64");
    }

    #[test]
    fn test_cpu_type_arm() {
        let header = MachOHeader::new(0xfeedface, 0x0000000c);
        assert_eq!(header.cpu_type_name(), "ARM");
    }

    #[test]
    fn test_cpu_type_arm64() {
        let header = MachOHeader::new(0xfeedfacf, 0x0100000c);
        assert_eq!(header.cpu_type_name(), "ARM64");
    }

    #[test]
    fn test_cpu_type_unknown() {
        let header = MachOHeader::new(0xfeedface, 0xffffffff);
        assert_eq!(header.cpu_type_name(), "Unknown");
    }
}
