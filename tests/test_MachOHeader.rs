use mor::MachOHeader;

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
