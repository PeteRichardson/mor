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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_macho_header_creation() {
        let header = MachOHeader::new(0xfeedface);
        assert_eq!(header.magic_number(), 0xfeedface);
    }
}
