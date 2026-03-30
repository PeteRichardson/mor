# 0001: Use sorted static array for lc_name lookup table

**Status:** Accepted  
**Date:** 2026-03-30  
**Deciders:** Pete

---

## Context and Problem

The `lc_name` function maps Mach-O load command IDs to their canonical string names (e.g. `0x80000028` → `"LC_MAIN"`). The original implementation was a 65-arm `match` expression. The question was: should this table be extracted into a dedicated data structure, and if so, which one?

Three candidates came up: a fixed-length array indexed by the low byte of the command ID, a `HashMap`, and a sorted static array with binary search.

## Requirements

- No new crate dependencies
- No heap allocation or runtime initialization cost
- The table must be a public `const` so callers can iterate all known commands
- Must correctly distinguish commands that share the same low byte but differ in the dyld-required bit (e.g. `0x22` / `0x80000022`)
- Must handle the full command ID as the key — both plain values and values with `0x80000000` set

## Options Considered

### Option A: Fixed-length array indexed by low byte

A `[Option<&str>; 0x36]` array where each entry is indexed by `cmd & 0xFF`, stripping the dyld-required high bit before lookup.

**Pros:**
- O(1) lookup, simple indexing expression
- Easy to read — array position directly corresponds to the Apple-assigned command number

**Cons:**
- `0x22` (`LC_DYLD_INFO`) and `0x80000022` (`LC_DYLD_INFO_ONLY`) both map to index `0x22` — one name would be silently lost
- Requires masking the key before lookup, hiding the distinction between plain and dyld-required commands

### Option B: `HashMap<u32, &str>`

A standard hash map populated at runtime.

**Pros:**
- Familiar to most Rust developers
- O(1) average lookup

**Cons:**
- Cannot be `const` — requires heap allocation and runtime initialization (`OnceLock` or `lazy_static`)
- More boilerplate for a purely read-only table
- Higher memory overhead than a flat array

### Option C: Sorted static slice + binary search

A `pub const LC_COMMANDS: &[(u32, &str)]` sorted ascending by `u32` key, with `lc_name` doing `binary_search_by_key`.

**Pros:**
- `const` — lives in the binary's read-only data segment, zero runtime cost
- No dependencies, no initialization boilerplate
- Full `u32` key preserves the distinction between all command variants
- Public slice enables iteration over all known commands
- O(log n) — ~6 comparisons for 65 entries, negligible in practice

**Cons:**
- Entries must be kept in sorted order manually (the compiler does not enforce this)
- O(log n) rather than O(1), though immaterial at this table size

## Decision

**Chosen: Option C — sorted static slice + binary search**

The fixed-length array (Option A) was eliminated by the `0x22`/`0x80000022` collision: `LC_DYLD_INFO` and `LC_DYLD_INFO_ONLY` cannot be distinguished if the high bit is stripped. A `HashMap` (Option B) was eliminated by the requirement for a `const`-compatible structure with no heap allocation. The sorted slice satisfies all requirements: it is `const`, dependency-free, correctly handles the full 32-bit key space, and is publicly iterable. The O(log n) vs O(1) trade-off is irrelevant for a 65-entry table.

## Consequences

**Positive:**
- Zero runtime cost — table is baked into the binary's read-only segment
- No additional dependencies
- Public `LC_COMMANDS` slice lets callers enumerate all known commands (e.g. for documentation or validation tooling)

**Negative / Trade-offs:**
- Sorted order is a convention, not enforced by the compiler — a future entry added out of order will silently cause `binary_search_by_key` to miss it. This should be caught by existing tests, but it is not a compile-time error.

**Neutral / Watch:**
- If the table grows substantially (hundreds of entries), `phf::Map` (a compile-time perfect hash, no runtime cost, O(1)) would be the right next step

---

*Generated from conversation on 2026-03-30*
