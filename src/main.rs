use clap::Parser;
use std::{fs, io, os::unix::fs::PermissionsExt, path::Path};

#[derive(Parser, Debug)]
#[command(about = "create directories")]
struct Args {
    /// Directory name or list directories name
    #[arg(required = true)]
    directory: Vec<String>,

    /// Enable verbose output
    #[arg(short, long, default_value_t = false)]
    verbose: bool,

    /// Permission mode
    #[arg(short, long)]
    mode: Option<String>,
}

fn main() -> std::io::Result<()> {
    let args: Args = Args::parse();

    for dir in args.directory {
        let path: &Path = Path::new(&dir);

        if path.exists() {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "File Exists"));
        }

        fs::create_dir_all(path)?;

        if args.verbose {
            println!("Created directory {:?}", &dir);
        }

        if let Some(mode_str) = &args.mode {
            match u32::from_str_radix(mode_str, 8) {
                Ok(mode) => match fs::set_permissions(path, fs::Permissions::from_mode(mode)) {
                    Ok(_) => {
                        if args.verbose {
                            println!("Apply permission mode: {:?}", mode_str);
                        }
                    }
                    Err(e) => {
                        return Err(e);
                    }
                },
                Err(_) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "Incorrect mode",
                    ));
                }
            }
        }
    }

    Ok(())
}
