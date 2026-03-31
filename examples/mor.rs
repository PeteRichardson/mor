use clap::{Parser, Subcommand, ValueEnum};
use mor::{CpuType, LoadCommand, MachOEnumerable, MachOHeader, ParsableItem, SegmentCommand64};

#[derive(Parser)]
#[command(name = "mor")]
#[command(about = "Mach-O file analyzer", long_about = None)]
struct Cli {
    /// Architecture to extract from universal binary (x86_64, arm64, etc.)
    /// Can also be set via ARCH environment variable
    /// Defaults to the current machine's architecture
    #[arg(long, global = true, value_name = "ARCH")]
    arch: Option<String>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Dump detailed information about Mach-O structures
    ///
    /// Usage: mor dump [TYPES...] FILE
    ///
    /// TYPES can be: headers, commands, segments, sections.
    /// If no types are given, all types are dumped.
    Dump {
        /// Types to dump, followed by the file to analyze.
        /// The last argument is always the file.
        #[arg(required = true)]
        args: Vec<String>,
    },
    /// List one-line summaries of Mach-O structures
    List {
        /// Type to list
        #[arg(value_enum)]
        type_: ListType,

        /// File to analyze
        #[arg(value_name = "FILE")]
        file: String,
    },
}

#[derive(Clone, Debug, PartialEq, ValueEnum)]
enum DumpType {
    Headers,
    Commands,
    Segments,
    Sections,
}

#[derive(Clone, ValueEnum)]
enum ListType {
    Commands,
    Segments,
    Sections,
    Symbols,
}

fn get_current_machine_arch() -> Option<CpuType> {
    match std::env::consts::ARCH {
        "aarch64" => Some(CpuType::Arm64),
        "x86_64" => Some(CpuType::X86_64),
        "arm" => Some(CpuType::Arm),
        "x86" => Some(CpuType::X86),
        "powerpc" => Some(CpuType::PowerPC),
        "powerpc64" => Some(CpuType::PowerPC64),
        _ => None,
    }
}

fn resolve_arch(arch_arg: Option<String>) -> Option<CpuType> {
    let arch_str = arch_arg.or_else(|| std::env::var("ARCH").ok());

    match arch_str {
        Some(s) => match CpuType::from_str(&s) {
            Some(cpu) => Some(cpu),
            None => {
                eprintln!(
                    "Error: Unknown architecture '{}'. Valid options: x86_64, arm64, arm, powerpc, powerpc64",
                    s
                );
                std::process::exit(1);
            }
        },
        None => get_current_machine_arch(),
    }
}

fn parse_dump_type(s: &str) -> Option<DumpType> {
    match s {
        "headers" => Some(DumpType::Headers),
        "commands" => Some(DumpType::Commands),
        "segments" => Some(DumpType::Segments),
        "sections" => Some(DumpType::Sections),
        _ => None,
    }
}

/// Parse dump subcommand args: all leading known type names are types,
/// the last argument is the file. If only one arg, it's the file and
/// all types are dumped.
fn parse_dump_args(args: &[String]) -> Result<(Vec<DumpType>, &str), String> {
    if args.is_empty() {
        return Err("dump requires at least a file argument".to_string());
    }

    let file = &args[args.len() - 1];
    let type_args = &args[..args.len() - 1];

    let types = if type_args.is_empty() {
        vec![
            DumpType::Headers,
            DumpType::Commands,
            DumpType::Segments,
            DumpType::Sections,
        ]
    } else {
        type_args
            .iter()
            .map(|s| {
                parse_dump_type(s).ok_or_else(|| {
                    format!(
                        "Unknown dump type '{}'. Valid types: headers, commands, segments, sections",
                        s
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>()?
    };

    Ok((types, file))
}

fn run_enumerate<T: ParsableItem + MachOEnumerable>(
    file: &str,
    arch: Option<CpuType>,
    render: fn(usize, &T),
) {
    match T::enumerate(file, arch) {
        Ok(items) => {
            for (i, item) in &items {
                render(*i, item);
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

fn main() {
    let cli = Cli::parse();
    let cpu_type = resolve_arch(cli.arch);

    match cli.command {
        Command::Dump { args } => {
            let (types, file) = match parse_dump_args(&args) {
                Ok(result) => result,
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            };

            for dump_type in &types {
                match dump_type {
                    DumpType::Headers => {
                        run_enumerate::<MachOHeader>(&file, cpu_type, |_, item| item.detail());
                    }
                    DumpType::Commands => {
                        run_enumerate::<LoadCommand>(&file, cpu_type, |_, item| item.detail());
                    }
                    DumpType::Segments => {
                        run_enumerate::<SegmentCommand64>(&file, cpu_type, |_, item| item.detail());
                    }
                    DumpType::Sections => {
                        println!("(sections not yet implemented)");
                    }
                }
            }
        }
        Command::List { type_, file } => match type_ {
            ListType::Commands => {
                run_enumerate::<LoadCommand>(&file, cpu_type, |i, item| {
                    println!("{:3}: {}", i, item.summary());
                });
            }
            ListType::Segments => {
                run_enumerate::<SegmentCommand64>(&file, cpu_type, |i, item| {
                    println!("{:3}: {}", i, item.summary());
                });
            }
            ListType::Sections => {
                println!("(sections not yet implemented)");
            }
            ListType::Symbols => {
                println!("(symbols not yet implemented)");
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(strs: &[&str]) -> Vec<String> {
        strs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn test_parse_dump_type_valid() {
        assert_eq!(parse_dump_type("headers"), Some(DumpType::Headers));
        assert_eq!(parse_dump_type("commands"), Some(DumpType::Commands));
        assert_eq!(parse_dump_type("segments"), Some(DumpType::Segments));
        assert_eq!(parse_dump_type("sections"), Some(DumpType::Sections));
    }

    #[test]
    fn test_parse_dump_type_invalid() {
        assert_eq!(parse_dump_type("unknown"), None);
        assert_eq!(parse_dump_type("Headers"), None);
        assert_eq!(parse_dump_type(""), None);
    }

    #[test]
    fn test_parse_dump_args_file_only() {
        let a = args(&["./armls"]);
        let (types, file) = parse_dump_args(&a).unwrap();
        assert_eq!(file, "./armls");
        assert_eq!(types.len(), 4);
        assert_eq!(types[0], DumpType::Headers);
        assert_eq!(types[1], DumpType::Commands);
        assert_eq!(types[2], DumpType::Segments);
        assert_eq!(types[3], DumpType::Sections);
    }

    #[test]
    fn test_parse_dump_args_single_type() {
        let a = args(&["segments", "./armls"]);
        let (types, file) = parse_dump_args(&a).unwrap();
        assert_eq!(file, "./armls");
        assert_eq!(types, vec![DumpType::Segments]);
    }

    #[test]
    fn test_parse_dump_args_multiple_types() {
        let a = args(&["headers", "commands", "./binary"]);
        let (types, file) = parse_dump_args(&a).unwrap();
        assert_eq!(file, "./binary");
        assert_eq!(types, vec![DumpType::Headers, DumpType::Commands]);
    }

    #[test]
    fn test_parse_dump_args_unknown_type_error() {
        let a = args(&["headers", "bogus", "./armls"]);
        let result = parse_dump_args(&a);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("bogus"));
    }

    #[test]
    fn test_parse_dump_args_empty() {
        let a: Vec<String> = vec![];
        assert!(parse_dump_args(&a).is_err());
    }
}
