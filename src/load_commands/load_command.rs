//! Typed `LoadCommand` enum with parsing, enumeration, and display.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use crate::load_commands::lc_name;
use crate::load_commands::lc_segment::SegmentCommand64;
use crate::traits::{MachOEnumerable, ParsableItem};
use crate::{CpuType, macho_slice_offset};

/// A parsed Mach-O load command.
///
/// Typed variants carry fully parsed fields; unrecognized commands
/// fall through to `Unknown` with just the raw cmd id and size.
#[derive(Debug)]
pub enum LoadCommand {
    /// LC_SEGMENT_64 (0x19)
    Segment64(SegmentCommand64),

    /// LC_LOAD_DYLIB (0x0c)
    LoadDylib {
        path: String,
        timestamp: u32,
        current_version: u32,
        compat_version: u32,
    },

    /// Any command not yet given a typed variant.
    Unknown { cmd: u32, cmdsize: u32 },
}

impl LoadCommand {
    /// Returns the raw load command ID for this command.
    pub fn cmd_id(&self) -> u32 {
        match self {
            LoadCommand::Segment64(_) => 0x19,
            LoadCommand::LoadDylib { .. } => 0x0c,
            LoadCommand::Unknown { cmd, .. } => *cmd,
        }
    }

    /// Returns the canonical name string for this command, e.g. `"LC_SEGMENT_64"`.
    ///
    /// Delegates to `lc_name` for all variants — `lc_name` is the single
    /// source of truth for command ID → name mapping.
    pub fn name(&self) -> &'static str {
        lc_name(self.cmd_id())
    }
}

impl ParsableItem for LoadCommand {
    fn summary(&self) -> String {
        match self {
            LoadCommand::Segment64(seg) => {
                format!("{}: {}", self.name(), seg.segment_name,)
            }
            LoadCommand::LoadDylib { path, .. } => {
                format!("{}: {}", self.name(), path)
            }
            LoadCommand::Unknown { cmd, cmdsize } => {
                format!("{} (0x{:x}, size: {})", self.name(), cmd, cmdsize)
            }
        }
    }

    fn detail(&self) {
        match self {
            LoadCommand::Segment64(seg) => {
                seg.dump();
            }
            LoadCommand::LoadDylib {
                path,
                timestamp,
                current_version,
                compat_version,
            } => {
                println!("{}", self.name());
                println!("  Path:              {}", path);
                println!("  Timestamp:         {}", timestamp);
                println!(
                    "  Current Version:   {}.{}.{}",
                    current_version >> 16,
                    (current_version >> 8) & 0xff,
                    current_version & 0xff,
                );
                println!(
                    "  Compat Version:    {}.{}.{}",
                    compat_version >> 16,
                    (compat_version >> 8) & 0xff,
                    compat_version & 0xff,
                );
            }
            LoadCommand::Unknown { cmd, cmdsize } => {
                println!("{} (0x{:x}, size: {})", self.name(), cmd, cmdsize,);
            }
        }
    }
}

impl MachOEnumerable for LoadCommand {
    fn enumerate(
        path: &str,
        arch: Option<CpuType>,
    ) -> Result<Vec<(usize, Self)>, Box<dyn std::error::Error>> {
        let offset = macho_slice_offset(path, arch)?;
        let mut file = File::open(path)?;

        // Seek to the Mach-O header and read n_cmds
        file.seek(SeekFrom::Start(offset))?;
        let mut header_buf = [0u8; 32];
        file.read_exact(&mut header_buf)?;
        let n_cmds = u32::from_le_bytes([
            header_buf[16],
            header_buf[17],
            header_buf[18],
            header_buf[19],
        ]);

        // Load commands begin immediately after the 32-byte header
        let lc_start = offset + 32;
        file.seek(SeekFrom::Start(lc_start))?;

        let mut results = Vec::new();

        for i in 0..n_cmds as usize {
            // Read the 8-byte (cmd, cmdsize) prefix
            let mut prefix = [0u8; 8];
            file.read_exact(&mut prefix)?;
            let cmd = u32::from_le_bytes([prefix[0], prefix[1], prefix[2], prefix[3]]);
            let cmdsize = u32::from_le_bytes([prefix[4], prefix[5], prefix[6], prefix[7]]);

            let remaining = (cmdsize as usize).saturating_sub(8);
            let mut body = vec![0u8; remaining];
            file.read_exact(&mut body)?;

            let lc = match cmd {
                0x19 => {
                    // LC_SEGMENT_64
                    let mut cursor = std::io::Cursor::new(&body);
                    match SegmentCommand64::from_reader(&mut cursor) {
                        Ok(seg) => LoadCommand::Segment64(seg),
                        Err(_) => LoadCommand::Unknown { cmd, cmdsize },
                    }
                }
                0x0c => {
                    // LC_LOAD_DYLIB
                    parse_load_dylib(&body, cmdsize)
                }
                _ => LoadCommand::Unknown { cmd, cmdsize },
            };

            results.push((i, lc));
        }

        Ok(results)
    }
}

/// Parse an LC_LOAD_DYLIB command body (after the 8-byte cmd/cmdsize prefix).
///
/// Layout (from Apple's loader.h):
///   u32 name_offset   — offset from start of load command to the C string
///   u32 timestamp
///   u32 current_version
///   u32 compat_version
///   <name string at name_offset bytes from the start of the full load command>
fn parse_load_dylib(body: &[u8], cmdsize: u32) -> LoadCommand {
    if body.len() < 16 {
        return LoadCommand::Unknown { cmd: 0x0c, cmdsize };
    }

    let name_offset = u32::from_le_bytes([body[0], body[1], body[2], body[3]]) as usize;
    let timestamp = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
    let current_version = u32::from_le_bytes([body[8], body[9], body[10], body[11]]);
    let compat_version = u32::from_le_bytes([body[12], body[13], body[14], body[15]]);

    // name_offset is relative to the start of the load command (including the
    // 8-byte cmd/cmdsize prefix we already consumed). Adjust to be relative
    // to the body slice we have.
    let string_start = name_offset.saturating_sub(8);
    let path = if string_start < body.len() {
        let slice = &body[string_start..];
        let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
        String::from_utf8_lossy(&slice[..end]).to_string()
    } else {
        "<invalid offset>".to_string()
    };

    LoadCommand::LoadDylib {
        path,
        timestamp,
        current_version,
        compat_version,
    }
}
