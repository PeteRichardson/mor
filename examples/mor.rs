use mor::MachOHeader;

fn main() {
    println!("MachOHeader Example");
    println!("==================");

    // Create a MachOHeader with a standard Mach-O magic number
    let header = MachOHeader::new(0xfeedface);
    println!(
        "Created MachOHeader with magic number: 0x{:x}",
        header.magic_number()
    );

    // Create another header with 64-bit magic number
    let header_64 = MachOHeader::new(0xfeedfacf);
    println!(
        "Created 64-bit MachOHeader with magic number: 0x{:x}",
        header_64.magic_number()
    );

    println!("\nExample completed successfully!");
}
