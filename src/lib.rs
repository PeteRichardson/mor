use std::fs::File;
use std::io::Read;

pub struct MachOHeader {
    magic_number: u32,
}

impl MachOHeader {
    /// Creates a new MachOHeader with the given magic number
    pub fn new(magic_number: u32) -> Self {
        MachOHeader { magic_number }
    }

    /// Returns the magic number of this Mach-O header
    pub fn magic_number(&self) -> u32 {
        self.magic_number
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
}

pub struct MachO {
    header: MachOHeader,
}

impl MachO {
    /// Creates a MachO instance from a file path
    /// Returns an error if the file is not a valid Mach-O file
    pub fn from_path(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut file = File::open(path)?;
        let mut buffer = [0u8; 4];
        file.read_exact(&mut buffer)?;

        let magic_number = u32::from_le_bytes(buffer);
        let header = MachOHeader::new(magic_number);

        // Validate that it's actually a Mach-O file
        if header.architecture().is_none() {
            return Err("Not a Mach-O file".into());
        }

        Ok(MachO { header })
    }

    /// Dumps the Mach-O header information
    pub fn dump(&self) {
        let arch = self
            .header
            .architecture()
            .expect("Should have validated magic number");
        println!(
            "Mach-O header information:\nMagic:\t {} Mach-O [0x{:08x}]",
            arch,
            self.header.magic_number()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_macho_header_creation() {
        let header = MachOHeader::new(0xfeedface);
        assert_eq!(header.magic_number(), 0xfeedface);
    }

    #[test]
    fn test_32bit_big_endian_macho() {
        let header = MachOHeader::new(0xfeedface);
        assert_eq!(header.architecture(), Some("32-bit"));
    }

    #[test]
    fn test_32bit_little_endian_macho() {
        let header = MachOHeader::new(0xcefaedfe);
        assert_eq!(header.architecture(), Some("32-bit"));
    }

    #[test]
    fn test_64bit_big_endian_macho() {
        let header = MachOHeader::new(0xfeedfacf);
        assert_eq!(header.architecture(), Some("64-bit"));
    }

    #[test]
    fn test_64bit_little_endian_macho() {
        let header = MachOHeader::new(0xcffaedfe);
        assert_eq!(header.architecture(), Some("64-bit"));
    }

    #[test]
    fn test_invalid_magic_number() {
        let header = MachOHeader::new(0xdeadbeef);
        assert_eq!(header.architecture(), None);
    }

    #[test]
    fn test_zero_magic_number() {
        let header = MachOHeader::new(0x00000000);
        assert_eq!(header.architecture(), None);
    }
}
