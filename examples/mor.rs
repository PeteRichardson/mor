use clap::Parser;
use mor::{CpuType, MachO};
use std::collections::HashMap;

#[derive(Parser)]
#[command(name = "mor")]
#[command(about = "Mach-O file analyzer", long_about = None)]
struct Args {
    /// File to analyze
    #[arg(value_name = "FILE")]
    filename: String,

    /// Show information: comma-separated list of types (headers, commands, segments, sections)
    /// Supports aliases: h/head/headers, c/cmd/cmds/commands, seg/segments, sec/sections
    /// Group aliases: all (all types), l (commands + segments + sections, linker-related)
    /// Defaults to "all" if not specified
    #[arg(short, long, value_name = "TYPES")]
    show: Option<String>,

    /// Architecture to extract from universal binary (x86_64, arm64, etc.)
    /// Can also be set via ARCH environment variable
    /// Defaults to the current machine's architecture (e.g., arm64 on Apple Silicon)
    #[arg(long, value_name = "ARCH")]
    arch: Option<String>,
}

fn parse_show_types(show_arg: &str) -> Result<Vec<String>, String> {
    // Map of aliases to canonical dump type names
    // Aliases can map to single types or groups of types
    let aliases: HashMap<&str, Vec<&str>> = [
        // Individual types
        ("h", vec!["headers"]),
        ("head", vec!["headers"]),
        ("headers", vec!["headers"]),
        ("c", vec!["commands"]),
        ("cmd", vec!["commands"]),
        ("cmds", vec!["commands"]),
        ("commands", vec!["commands"]),
        ("s", vec!["segments"]),
        ("seg", vec!["segments"]),
        ("segments", vec!["segments"]),
        ("sec", vec!["sections"]),
        ("section", vec!["sections"]),
        ("sections", vec!["sections"]),
        // Groups/aliases for multiple types
        ("all", vec!["headers", "commands", "segments", "sections"]),
        ("l", vec!["commands", "segments", "sections"]), // linker-related
    ]
    .iter()
    .cloned()
    .collect();

    let mut show_types = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for item in show_arg.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }

        match aliases.get(item) {
            Some(types) => {
                for canonical in types {
                    if seen.insert(*canonical) {
                        show_types.push(canonical.to_string());
                    }
                }
            }
            None => {
                return Err(format!(
                    "Unknown show type: '{}'. Valid types: headers, commands, segments, sections. Aliases: all, l (linker)",
                    item
                ));
            }
        }
    }

    Ok(show_types)
}

fn get_current_machine_arch() -> Option<CpuType> {
    // Map the compile-time target architecture to CpuType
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

fn main() {
    let mut args = Args::parse();

    // Check ARCH environment variable if --arch not specified
    if args.arch.is_none() {
        if let Ok(env_arch) = std::env::var("ARCH") {
            args.arch = Some(env_arch);
        }
    }

    // Parse the architecture, defaulting to the current machine's architecture
    let cpu_type = match &args.arch {
        Some(arch_str) => match CpuType::from_str(arch_str) {
            Some(cpu) => Some(cpu),
            None => {
                eprintln!(
                    "Error: Unknown architecture '{}'. Valid options: x86_64, arm64, arm, powerpc, powerpc64",
                    arch_str
                );
                std::process::exit(1);
            }
        },
        None => {
            // Default to the current machine's architecture for universal binaries
            get_current_machine_arch()
        }
    };

    match MachO::from_path_with_arch(&args.filename, cpu_type) {
        Ok(macho) => {
            // Default to showing all types if nothing is specified
            let show_arg = args.show.as_deref().unwrap_or("all");

            match parse_show_types(show_arg) {
                Ok(show_types) => {
                    for show_type in show_types {
                        match show_type.as_str() {
                            "headers" => macho.dump(),
                            "commands" => {
                                if let Err(e) = macho.dump_commands(&args.filename) {
                                    eprintln!("Error reading load commands: {}", e);
                                }
                            }
                            "segments" => {
                                println!("Segments:");
                                println!("(segments not yet implemented)");
                            }
                            "sections" => {
                                println!("Sections:");
                                println!("(sections not yet implemented)");
                            }
                            _ => {}
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_individual_types() {
        assert_eq!(parse_show_types("h").unwrap(), vec!["headers"]);
        assert_eq!(parse_show_types("s").unwrap(), vec!["segments"]);
        assert_eq!(parse_show_types("sec").unwrap(), vec!["sections"]);
    }

    #[test]
    fn test_single_aliases() {
        assert_eq!(parse_show_types("headers").unwrap(), vec!["headers"]);
        assert_eq!(parse_show_types("head").unwrap(), vec!["headers"]);
        assert_eq!(parse_show_types("segments").unwrap(), vec!["segments"]);
        assert_eq!(parse_show_types("seg").unwrap(), vec!["segments"]);
        assert_eq!(parse_show_types("sections").unwrap(), vec!["sections"]);
        assert_eq!(parse_show_types("section").unwrap(), vec!["sections"]);
    }

    #[test]
    fn test_group_aliases() {
        let all = parse_show_types("all").unwrap();
        assert_eq!(all.len(), 3);
        assert!(all.contains(&"headers".to_string()));
        assert!(all.contains(&"segments".to_string()));
        assert!(all.contains(&"sections".to_string()));

        let linker = parse_show_types("l").unwrap();
        assert_eq!(linker.len(), 2);
        assert!(linker.contains(&"segments".to_string()));
        assert!(linker.contains(&"sections".to_string()));
        assert!(!linker.contains(&"headers".to_string()));
    }

    #[test]
    fn test_comma_separated() {
        let result = parse_show_types("h,seg").unwrap();
        assert_eq!(result.len(), 2);
        assert!(result.contains(&"headers".to_string()));
        assert!(result.contains(&"segments".to_string()));
    }

    #[test]
    fn test_comma_separated_with_spaces() {
        let result = parse_show_types("h , seg , sec").unwrap();
        assert_eq!(result.len(), 3);
        assert!(result.contains(&"headers".to_string()));
        assert!(result.contains(&"segments".to_string()));
        assert!(result.contains(&"sections".to_string()));
    }

    #[test]
    fn test_deduplication() {
        let result = parse_show_types("h,headers,head").unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], "headers");
    }

    #[test]
    fn test_group_alias_deduplication() {
        let result = parse_show_types("all,h,seg").unwrap();
        assert_eq!(result.len(), 3);
        assert!(result.contains(&"headers".to_string()));
        assert!(result.contains(&"segments".to_string()));
        assert!(result.contains(&"sections".to_string()));
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(parse_show_types("").unwrap(), vec![] as Vec<String>);
    }

    #[test]
    fn test_only_commas() {
        assert_eq!(parse_show_types(",,,").unwrap(), vec![] as Vec<String>);
    }

    #[test]
    fn test_unknown_type_error() {
        let result = parse_show_types("h,unknown");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("unknown"));
    }

    #[test]
    fn test_invalid_single_char() {
        let result = parse_show_types("x");
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_type_in_group() {
        let result = parse_show_types("headers,invalid,segments");
        assert!(result.is_err());
    }

    #[test]
    fn test_whitespace_only() {
        assert_eq!(parse_show_types("   ").unwrap(), vec![] as Vec<String>);
    }
}
