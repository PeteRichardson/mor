mod macho_header;

use std::fs::File;
use std::io::Read;

pub use macho_header::MachOHeader;

#[derive(Debug)]
pub struct MachO {
    header: MachOHeader,
}

impl MachO {
    /// Creates a MachO instance from a file path
    /// Returns an error if the file is not a valid Mach-O file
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

    /// Dumps the Mach-O header information
    pub fn dump(&self) {
        self.header.dump();
    }
}
