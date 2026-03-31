//! Load command parsing and handling.

pub mod lc_segment;
pub mod lc_table;
pub mod load_command;

pub use lc_segment::SegmentCommand64;
pub use lc_table::LC_COMMANDS;
pub use load_command::LoadCommand;

/// Returns the canonical name string for a Mach-O load command ID.
///
/// Values are sourced from Apple's XNU `EXTERNAL_HEADERS/mach-o/loader.h`.
/// Commands that require dyld (bit `0x80000000`) are listed with their
/// fully-combined literal value (e.g. `LC_MAIN` = `0x80000028`).
/// Unknown commands return `"LC_UNKNOWN"`.
pub fn lc_name(cmd: u32) -> &'static str {
    LC_COMMANDS
        .binary_search_by_key(&cmd, |&(k, _)| k)
        .map(|i| LC_COMMANDS[i].1)
        .unwrap_or("LC_UNKNOWN")
}
