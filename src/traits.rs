//! Traits for Mach-O item display and enumeration.

use crate::CpuType;

/// Display trait for Mach-O items — provides one-line summary and full detail output.
pub trait ParsableItem {
    /// One-line summary for `list` subcommand output.
    fn summary(&self) -> String;

    /// Full detailed output for `dump` subcommand output.
    fn detail(&self);
}

/// Enumeration trait for Mach-O items — constructs typed items from a binary file.
pub trait MachOEnumerable: Sized {
    /// Parse and return all items of this type from the given Mach-O file.
    ///
    /// Returns `(index, item)` pairs, where index is the zero-based position
    /// within the file (e.g. load command index, segment index).
    fn enumerate(
        path: &str,
        arch: Option<CpuType>,
    ) -> Result<Vec<(usize, Self)>, Box<dyn std::error::Error>>;
}
