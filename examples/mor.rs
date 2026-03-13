use clap::Parser;
use mor::MachOHeader;
use std::fs::File;
use std::io::Read;

#[derive(Parser)]
#[command(name = "mor")]
#[command(about = "Mach-O file analyzer", long_about = None)]
struct Args {
    /// File to analyze
    #[arg(value_name = "FILE")]
    filename: String,
}

fn main() {
    let args = Args::parse();

    // Try to open and read the file
    match File::open(&args.filename) {
        Ok(mut file) => {
            let mut buffer = [0u8; 4];
            match file.read_exact(&mut buffer) {
                Ok(_) => {
                    // Convert the first 4 bytes to a u32 (little-endian)
                    let magic_number = u32::from_le_bytes(buffer);
                    let header = MachOHeader::new(magic_number);

                    match header.architecture() {
                        Some(arch) => println!(
                            "Mach-O header information:\nMagic:\t {} Mach-O [0x{:08x}]",
                            arch,
                            header.magic_number()
                        ),
                        None => println!("Not a Mach-O file"),
                    }
                }
                Err(e) => {
                    eprintln!("Error reading file: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("Error opening file: {}", e);
            std::process::exit(1);
        }
    }
}
