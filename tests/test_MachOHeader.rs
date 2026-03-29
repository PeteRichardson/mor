use mor::{MachO, MachOHeader, lc_name};
use std::fs::File;
use std::io::Write;
use std::path::Path;

#[test]
fn test_macho_header_initialization() {
    let header = MachOHeader::new(0xfeedface, 0x00000007, 0x00000003, 0x00000001, 0, 0, 0, 0);
    assert_eq!(header.magic_number(), 0xfeedface);
    assert_eq!(header.cpu_type(), 0x00000007);
    assert_eq!(header.cpu_subtype(), 0x00000003);
    assert_eq!(header.file_type(), 0x00000001);
}

#[test]
fn test_macho_header_with_different_magic() {
    let header = MachOHeader::new(0xcefaedfe, 0x00000012, 0x00000000, 0x00000002, 1, 100, 0, 0);
    assert_eq!(header.magic_number(), 0xcefaedfe);
    assert_eq!(header.cpu_type(), 0x00000012);
    assert_eq!(header.file_type(), 0x00000002);
    assert_eq!(header.n_cmds(), 1);
    assert_eq!(header.size_of_cmds(), 100);
}

// Helper function to create a temporary test file with full Mach-O header
fn create_test_macho_file(
    path: &Path,
    magic_bytes: &[u8; 4],
    cpu_type_bytes: &[u8; 4],
    cpu_subtype_bytes: &[u8; 4],
    file_type_bytes: &[u8; 4],
    ncmds_bytes: &[u8; 4],
    sizeofcmds_bytes: &[u8; 4],
    flags_bytes: &[u8; 4],
    reserved_bytes: &[u8; 4],
) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(magic_bytes)?;
    file.write_all(cpu_type_bytes)?;
    file.write_all(cpu_subtype_bytes)?;
    file.write_all(file_type_bytes)?;
    file.write_all(ncmds_bytes)?;
    file.write_all(sizeofcmds_bytes)?;
    file.write_all(flags_bytes)?;
    file.write_all(reserved_bytes)?;
    // Add some padding to make it a more realistic file
    file.write_all(&[0u8; 100])?;
    Ok(())
}

#[test]
fn test_macho_from_path_32bit_big_endian_i386_object() {
    let path = std::env::temp_dir().join("test_macho_32be_i386_obj.bin");
    let magic_bytes = 0xfeedfaceu32.to_le_bytes();
    let cpu_bytes = 0x00000007u32.to_le_bytes();
    let cpu_sub_bytes = 0x00000003u32.to_le_bytes();
    let file_type_bytes = 0x00000001u32.to_le_bytes(); // MH_OBJECT
    let ncmds_bytes = 0x00000000u32.to_le_bytes();
    let sizeofcmds_bytes = 0x00000000u32.to_le_bytes();
    let flags_bytes = 0x00000000u32.to_le_bytes();
    let reserved_bytes = 0x00000000u32.to_le_bytes();

    create_test_macho_file(
        &path,
        &magic_bytes,
        &cpu_bytes,
        &cpu_sub_bytes,
        &file_type_bytes,
        &ncmds_bytes,
        &sizeofcmds_bytes,
        &flags_bytes,
        &reserved_bytes,
    )
    .expect("Failed to create test file");

    let macho = MachO::from_path(path.to_str().unwrap()).expect("Failed to load MachO");
    macho.dump();

    std::fs::remove_file(&path).ok();
}

#[test]
fn test_macho_from_path_64bit_x86_64_exe() {
    let path = std::env::temp_dir().join("test_macho_64_x86_64_exe.bin");
    let magic_bytes = 0xfeedfacfu32.to_le_bytes();
    let cpu_bytes = 0x00000012u32.to_le_bytes();
    let cpu_sub_bytes = 0x00000003u32.to_le_bytes();
    let file_type_bytes = 0x00000002u32.to_le_bytes(); // MH_EXECUTE
    let ncmds_bytes = 0x00000010u32.to_le_bytes();
    let sizeofcmds_bytes = 0x00000500u32.to_le_bytes();
    let flags_bytes = 0x00200085u32.to_le_bytes(); // PIE + DYLDLINK + TWOLEVEL
    let reserved_bytes = 0x00000000u32.to_le_bytes();

    create_test_macho_file(
        &path,
        &magic_bytes,
        &cpu_bytes,
        &cpu_sub_bytes,
        &file_type_bytes,
        &ncmds_bytes,
        &sizeofcmds_bytes,
        &flags_bytes,
        &reserved_bytes,
    )
    .expect("Failed to create test file");

    let macho = MachO::from_path(path.to_str().unwrap()).expect("Failed to load MachO");
    macho.dump();

    std::fs::remove_file(&path).ok();
}

#[test]
fn test_macho_from_path_64bit_dylib() {
    let path = std::env::temp_dir().join("test_macho_64_dylib.bin");
    let magic_bytes = 0xfeedfacfu32.to_le_bytes();
    let cpu_bytes = 0x00000012u32.to_le_bytes();
    let cpu_sub_bytes = 0x00000003u32.to_le_bytes();
    let file_type_bytes = 0x00000006u32.to_le_bytes(); // MH_DYLIB
    let ncmds_bytes = 0x0000000du32.to_le_bytes();
    let sizeofcmds_bytes = 0x00000480u32.to_le_bytes();
    let flags_bytes = 0x00200085u32.to_le_bytes();
    let reserved_bytes = 0x00000000u32.to_le_bytes();

    create_test_macho_file(
        &path,
        &magic_bytes,
        &cpu_bytes,
        &cpu_sub_bytes,
        &file_type_bytes,
        &ncmds_bytes,
        &sizeofcmds_bytes,
        &flags_bytes,
        &reserved_bytes,
    )
    .expect("Failed to create test file");

    let macho = MachO::from_path(path.to_str().unwrap()).expect("Failed to load MachO");
    macho.dump();

    std::fs::remove_file(&path).ok();
}

#[test]
fn test_macho_from_path_invalid_magic() {
    let path = std::env::temp_dir().join("test_macho_invalid.bin");
    let magic_bytes = 0xdeadbefu32.to_le_bytes();
    let cpu_bytes = 0x00000007u32.to_le_bytes();
    let cpu_sub_bytes = 0x00000003u32.to_le_bytes();
    let file_type_bytes = 0x00000001u32.to_le_bytes();
    let ncmds_bytes = 0x00000000u32.to_le_bytes();
    let sizeofcmds_bytes = 0x00000000u32.to_le_bytes();
    let flags_bytes = 0x00000000u32.to_le_bytes();
    let reserved_bytes = 0x00000000u32.to_le_bytes();

    create_test_macho_file(
        &path,
        &magic_bytes,
        &cpu_bytes,
        &cpu_sub_bytes,
        &file_type_bytes,
        &ncmds_bytes,
        &sizeofcmds_bytes,
        &flags_bytes,
        &reserved_bytes,
    )
    .expect("Failed to create test file");

    let result = MachO::from_path(path.to_str().unwrap());
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), "Not a Mach-O file");

    std::fs::remove_file(&path).ok();
}

#[test]
fn test_macho_from_path_file_not_found() {
    let result = MachO::from_path("/nonexistent/path/to/file.bin");
    assert!(result.is_err());
}

#[test]
fn test_macho_from_path_file_too_small() {
    let path = std::env::temp_dir().join("test_macho_small.bin");

    let mut file = File::create(&path).expect("Failed to create test file");
    file.write_all(&[0x00, 0x01])
        .expect("Failed to write test file");

    let result = MachO::from_path(path.to_str().unwrap());
    assert!(result.is_err());

    std::fs::remove_file(&path).ok();
}

#[test]
fn test_file_type_names() {
    let object = MachOHeader::new(0xfeedface, 0x00000007, 0, 0x01, 0, 0, 0, 0);
    assert_eq!(object.file_type_name(), "MH_OBJECT");

    let exe = MachOHeader::new(0xfeedfacf, 0x01000007, 0, 0x02, 0, 0, 0, 0);
    assert_eq!(exe.file_type_name(), "MH_EXECUTE");

    let dylib = MachOHeader::new(0xfeedfacf, 0x01000007, 0, 0x06, 0, 0, 0, 0);
    assert_eq!(dylib.file_type_name(), "MH_DYLIB");

    let unknown = MachOHeader::new(0xfeedface, 0x00000007, 0, 0xff, 0, 0, 0, 0);
    assert_eq!(unknown.file_type_name(), "Unknown");
}

#[test]
fn test_cpu_type_names() {
    let i386 = MachOHeader::new(0xfeedface, 0x00000007, 0, 0, 0, 0, 0, 0);
    assert_eq!(i386.cpu_type_name(), "i386");

    let x86_64 = MachOHeader::new(0xfeedfacf, 0x01000007, 0, 0, 0, 0, 0, 0);
    assert_eq!(x86_64.cpu_type_name(), "x86_64");

    let arm = MachOHeader::new(0xfeedface, 0x0000000c, 0, 0, 0, 0, 0, 0);
    assert_eq!(arm.cpu_type_name(), "ARM");

    let arm64 = MachOHeader::new(0xfeedfacf, 0x0100000c, 0, 0, 0, 0, 0, 0);
    assert_eq!(arm64.cpu_type_name(), "ARM64");
}

#[test]
fn test_flags() {
    let flags_dyldlink = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00000004, 0);
    assert!(flags_dyldlink.flag_dyldlink());
    assert!(!flags_dyldlink.flag_noundefs());

    let flags_twolevel = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00000080, 0);
    assert!(flags_twolevel.flag_twolevel());

    let flags_pie = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00200000, 0);
    assert!(flags_pie.flag_pie());

    let flags_none = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00000000, 0);
    assert!(!flags_none.flag_dyldlink());
}

#[test]
fn test_flags_string_output() {
    let header = MachOHeader::new(0xfeedfacf, 0x00000012, 0, 0, 0, 0, 0x00218085, 0);
    let flags_str = header.flags_string();
    assert_eq!(
        flags_str,
        "NOUNDEFS DYLDLINK TWOLEVEL WEAK_DEFINES BINDS_TO_WEAK PIE"
    );
}

#[test]
fn test_lc_name_plain_values() {
    assert_eq!(lc_name(0x01), "LC_SEGMENT");
    assert_eq!(lc_name(0x02), "LC_SYMTAB");
    assert_eq!(lc_name(0x0b), "LC_DYSYMTAB");
    assert_eq!(lc_name(0x0c), "LC_LOAD_DYLIB");
    assert_eq!(lc_name(0x0d), "LC_ID_DYLIB");
    assert_eq!(lc_name(0x0e), "LC_LOAD_DYLINKER");
    assert_eq!(lc_name(0x19), "LC_SEGMENT_64");
    assert_eq!(lc_name(0x1b), "LC_UUID");
    assert_eq!(lc_name(0x1d), "LC_CODE_SIGNATURE");
    assert_eq!(lc_name(0x26), "LC_FUNCTION_STARTS");
    assert_eq!(lc_name(0x29), "LC_DATA_IN_CODE");
    assert_eq!(lc_name(0x2a), "LC_SOURCE_VERSION");
    assert_eq!(lc_name(0x32), "LC_BUILD_VERSION");
}

#[test]
fn test_lc_name_req_dyld_values() {
    // Commands with LC_REQ_DYLD (0x80000000) baked in
    assert_eq!(lc_name(0x80000018), "LC_LOAD_WEAK_DYLIB");
    assert_eq!(lc_name(0x8000001c), "LC_RPATH");
    assert_eq!(lc_name(0x8000001f), "LC_REEXPORT_DYLIB");
    assert_eq!(lc_name(0x80000022), "LC_DYLD_INFO_ONLY");
    assert_eq!(lc_name(0x80000028), "LC_MAIN");
    assert_eq!(lc_name(0x80000033), "LC_DYLD_EXPORTS_TRIE");
    assert_eq!(lc_name(0x80000034), "LC_DYLD_CHAINED_FIXUPS");
    assert_eq!(lc_name(0x80000035), "LC_FILESET_ENTRY");
}

#[test]
fn test_lc_name_unknown() {
    assert_eq!(lc_name(0x00), "LC_UNKNOWN");
    assert_eq!(lc_name(0xff), "LC_UNKNOWN");
    assert_eq!(lc_name(0xdeadbeef), "LC_UNKNOWN");
}
