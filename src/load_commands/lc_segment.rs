//! LC_SEGMENT and LC_SEGMENT_64 load command parsing and display.

use std::io::Read;

use crate::traits::{MachOEnumerable, ParsableItem};
use crate::CpuType;

/// Represents an LC_SEGMENT_64 load command
#[derive(Debug)]
pub struct SegmentCommand64 {
    pub segment_name: String,
    pub vm_address: u64,
    pub vm_size: u64,
    pub file_offset: u64,
    pub file_size: u64,
    pub max_protection: u32,
    pub initial_protection: u32,
    pub num_sections: u32,
    pub flags: u32,
}

impl SegmentCommand64 {
    /// Parse a segment command from a file at the current position
    pub fn from_reader(reader: &mut dyn Read) -> std::io::Result<Self> {
        let mut segment_name = [0u8; 16];
        reader.read_exact(&mut segment_name)?;

        let mut buf = [0u8; 8];
        reader.read_exact(&mut buf)?;
        let vm_address = u64::from_le_bytes(buf);

        reader.read_exact(&mut buf)?;
        let vm_size = u64::from_le_bytes(buf);

        reader.read_exact(&mut buf)?;
        let file_offset = u64::from_le_bytes(buf);

        reader.read_exact(&mut buf)?;
        let file_size = u64::from_le_bytes(buf);

        let mut buf4 = [0u8; 4];
        reader.read_exact(&mut buf4)?;
        let max_protection = u32::from_le_bytes(buf4);

        reader.read_exact(&mut buf4)?;
        let initial_protection = u32::from_le_bytes(buf4);

        reader.read_exact(&mut buf4)?;
        let num_sections = u32::from_le_bytes(buf4);

        reader.read_exact(&mut buf4)?;
        let flags = u32::from_le_bytes(buf4);

        // Parse segment name (null-terminated C string)
        let name_end = segment_name.iter().position(|&b| b == 0).unwrap_or(16);
        let segment_name = String::from_utf8_lossy(&segment_name[..name_end]).to_string();

        Ok(SegmentCommand64 {
            segment_name,
            vm_address,
            vm_size,
            file_offset,
            file_size,
            max_protection,
            initial_protection,
            num_sections,
            flags,
        })
    }

    /// Format protection flags as a readable string (e.g., "r-x")
    fn format_protection(prot: u32) -> String {
        let r = if (prot & 1) != 0 { "r" } else { "-" };
        let w = if (prot & 2) != 0 { "w" } else { "-" };
        let x = if (prot & 4) != 0 { "x" } else { "-" };
        format!("{}{}{}", r, w, x)
    }

    /// Display the segment command information
    pub fn dump(&self) {
        println!("Segment: {}", self.segment_name);
        println!("  VM Address:        0x{:016x}", self.vm_address);
        println!("  VM Size:           0x{:x}", self.vm_size);
        println!("  File Offset:       0x{:x}", self.file_offset);
        println!("  File Size:         0x{:x}", self.file_size);
        println!(
            "  Protection:        {} / {}",
            Self::format_protection(self.max_protection),
            Self::format_protection(self.initial_protection)
        );
        println!("  Sections:          {}", self.num_sections);
        if self.flags != 0 {
            println!("  Flags:             0x{:x}", self.flags);
        }
    }
}

impl ParsableItem for SegmentCommand64 {
    fn summary(&self) -> String {
        format!(
            "{:<16} 0x{:x}..+0x{:x}  {}",
            self.segment_name,
            self.vm_address,
            self.vm_size,
            Self::format_protection(self.max_protection),
        )
    }

    fn detail(&self) {
        self.dump();
    }
}

impl MachOEnumerable for SegmentCommand64 {
    fn enumerate(
        path: &str,
        arch: Option<CpuType>,
    ) -> Result<Vec<(usize, Self)>, Box<dyn std::error::Error>> {
        use crate::load_commands::load_command::LoadCommand;

        let all_commands = LoadCommand::enumerate(path, arch)?;
        let mut segments = Vec::new();
        let mut seg_index = 0;
        for (_cmd_index, lc) in all_commands {
            if let LoadCommand::Segment64(seg) = lc {
                segments.push((seg_index, seg));
                seg_index += 1;
            }
        }
        Ok(segments)
    }
}
