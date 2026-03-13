use mor::{MachO, MachOHeader};
use std::fs::File;
use std::io::Write;
use std::path::Path;

#[test]
fn test_macho_header_initialization() {
    let header = MachOHeader::new(0xfeedface, 0x00000007);
    assert_eq!(header.magic_number(), 0xfeedface);
    assert_eq!(header.cpu_type(), 0x00000007);
}

#[test]
fn test_macho_header_with_different_magic() {
    let header = MachOHeader::new(0xcefaedfe, 0x00000012);
    assert_eq!(header.magic_number(), 0xcefaedfe);
    assert_eq!(header.cpu_type(), 0x00000012);
}

// Helper function to create a temporary test file with given magic number and CPU type
fn create_test_macho_file(
    path: &Path,
    magic_bytes: &[u8; 4],
    cpu_type_bytes: &[u8; 4],
) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(magic_bytes)?;
    file.write_all(cpu_type_bytes)?;
    // Add some padding to make it a more realistic file
    file.write_all(&[0u8; 100])?;
    Ok(())
}

#[test]
fn test_macho_from_path_32bit_big_endian_i386() {
    let path = std::env::temp_dir().join("test_macho_32be_i386.bin");
    let magic_bytes = 0xfeedfaceu32.to_le_bytes();
    let cpu_bytes = 0x00000007u32.to_le_bytes();

    create_test_macho_file(&path, &magic_bytes, &cpu_bytes).expect("Failed to create test file");

    let macho = MachO::from_path(path.to_str().unwrap()).expect("Failed to load MachO");
    macho.dump();

    std::fs::remove_file(&path).ok();
}

#[test]
fn test_macho_from_path_32bit_little_endian_arm() {
    let path = std::env::temp_dir().join("test_macho_32le_arm.bin");
    let magic_bytes = 0xcefaedfeu32.to_le_bytes();
    let cpu_bytes = 0x0000000cu32.to_le_bytes();

    create_test_macho_file(&path, &magic_bytes, &cpu_bytes).expect("Failed to create test file");

    let macho = MachO::from_path(path.to_str().unwrap()).expect("Failed to load MachO");
    macho.dump();

    std::fs::remove_file(&path).ok();
}

#[test]
fn test_macho_from_path_64bit_big_endian_x86_64() {
    let path = std::env::temp_dir().join("test_macho_64be_x86_64.bin");
    let magic_bytes = 0xfeedfacfu32.to_le_bytes();
    let cpu_bytes = 0x00000012u32.to_le_bytes();

    create_test_macho_file(&path, &magic_bytes, &cpu_bytes).expect("Failed to create test file");

    let macho = MachO::from_path(path.to_str().unwrap()).expect("Failed to load MachO");
    macho.dump();

    std::fs::remove_file(&path).ok();
}

#[test]
fn test_macho_from_path_64bit_little_endian_arm64() {
    let path = std::env::temp_dir().join("test_macho_64le_arm64.bin");
    let magic_bytes = 0xcffaedfeu32.to_le_bytes();
    let cpu_bytes = 0x0100000cu32.to_le_bytes();

    create_test_macho_file(&path, &magic_bytes, &cpu_bytes).expect("Failed to create test file");

    let macho = MachO::from_path(path.to_str().unwrap()).expect("Failed to load MachO");
    macho.dump();

    std::fs::remove_file(&path).ok();
}

#[test]
fn test_macho_from_path_invalid_magic() {
    let path = std::env::temp_dir().join("test_macho_invalid.bin");
    let magic_bytes = 0xdeadbefu32.to_le_bytes();
    let cpu_bytes = 0x00000007u32.to_le_bytes();

    create_test_macho_file(&path, &magic_bytes, &cpu_bytes).expect("Failed to create test file");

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
fn test_cpu_type_names() {
    let i386 = MachOHeader::new(0xfeedface, 0x00000007);
    assert_eq!(i386.cpu_type_name(), "i386");

    let x86_64 = MachOHeader::new(0xfeedfacf, 0x00000012);
    assert_eq!(x86_64.cpu_type_name(), "x86_64");

    let arm = MachOHeader::new(0xfeedface, 0x0000000c);
    assert_eq!(arm.cpu_type_name(), "ARM");

    let arm64 = MachOHeader::new(0xfeedfacf, 0x0100000c);
    assert_eq!(arm64.cpu_type_name(), "ARM64");

    let unknown = MachOHeader::new(0xfeedface, 0xffffffff);
    assert_eq!(unknown.cpu_type_name(), "Unknown");
}
