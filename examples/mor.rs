use clap::Parser;
use mor::MachO;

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

    match MachO::from_path(&args.filename) {
        Ok(macho) => macho.dump(),
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}
