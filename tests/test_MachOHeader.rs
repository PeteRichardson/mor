use mor::{MachOHeader, MachO};
use std::fs::File;
use std::io::Write;
use std::path::Path;

#[test]
fn test_macho_header_initialization() {
    let header = MachOHeader::new(0xfeedface);
    assert_eq!(header.magic_number(), 0xfeedface);
}

#[test]
fn test_macho_header_with_different_magic() {
    let header = MachOHeader::new(0xcefaedfe);
    assert_eq!(header.magic_number(), 0xcefaedfe);
}

// Helper function to create a temporary test file with given magic number bytes
fn create_test_macho_file(path: &Path, magic_bytes: &[u8; 4]) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(magic_bytes)?;
    // Add some padding to make it a more realistic file
    file.write_all(&[0u8; 100])?;
    Ok(())
}

#[test]
fn test_macho_from_path_32bit_big_endian() {
    let path = std::env::temp_dir().join("test_macho_32be.bin");
    let magic_bytes = 0xfeedfaceu32.to_le_bytes();
    
    create_test_macho_file(&path, &magic_bytes).expect("Failed to create test file");
    
    let macho = MachO::from_path(path.to_str().unwrap()).expect("Failed to load MachO");
    // Verify it doesn't panic (dump writes to stdout)
    macho.dump();
    
    std::fs::remove_file(&path).ok();
}

#[test]
fn test_macho_from_path_32bit_little_endian() {
    let path = std::env::temp_dir().join("test_macho_32le.bin");
    let magic_bytes = 0xcefaedfeu32.to_le_bytes();
    
    create_test_macho_file(&path, &magic_bytes).expect("Failed to create test file");
    
    let macho = MachO::from_path(path.to_str().unwrap()).expect("Failed to load MachO");
    macho.dump();
    
    std::fs::remove_file(&path).ok();
}

#[test]
fn test_macho_from_path_64bit_big_endian() {
    let path = std::env::temp_dir().join("test_macho_64be.bin");
    let magic_bytes = 0xfeedfacfu32.to_le_bytes();
    
    create_test_macho_file(&path, &magic_bytes).expect("Failed to create test file");
    
    let macho = MachO::from_path(path.to_str().unwrap()).expect("Failed to load MachO");
    macho.dump();
    
    std::fs::remove_file(&path).ok();
}

#[test]
fn test_macho_from_path_64bit_little_endian() {
    let path = std::env::temp_dir().join("test_macho_64le.bin");
    let magic_bytes = 0xcffaedfeu32.to_le_bytes();
    
    create_test_macho_file(&path, &magic_bytes).expect("Failed to create test file");
    
    let macho = MachO::from_path(path.to_str().unwrap()).expect("Failed to load MachO");
    macho.dump();
    
    std::fs::remove_file(&path).ok();
}

#[test]
fn test_macho_from_path_invalid_magic() {
    let path = std::env::temp_dir().join("test_macho_invalid.bin");
    let magic_bytes = 0xdeadbefu32.to_le_bytes();
    
    create_test_macho_file(&path, &magic_bytes).expect("Failed to create test file");
    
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
    file.write_all(&[0x00, 0x01]).expect("Failed to write test file");
    
    let result = MachO::from_path(path.to_str().unwrap());
    assert!(result.is_err());
    
    std::fs::remove_file(&path).ok();
}
