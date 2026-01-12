pub mod args;
pub mod error;

use args::Args;
use error::CliError;
use std::{fs, os::unix::fs::PermissionsExt, path::Path};

pub fn run(args: Args) -> Result<(), CliError> {
    for dir in args.directory {
        let path: &Path = Path::new(&dir);

        if path.exists() {
            return Err(CliError::FileExists(dir));
        }

        match fs::create_dir_all(path) {
            Ok(()) => {
                if args.verbose {
                    eprintln!("Created directory {}", &dir);
                }
            }
            Err(e) => return Err(CliError::FailCreateDirectory(e.to_string())),
        }

        if let Some(mode_str) = &args.mode {
            match u32::from_str_radix(mode_str, 8) {
                Ok(mode) => match fs::set_permissions(path, fs::Permissions::from_mode(mode)) {
                    Ok(_) => {
                        if args.verbose {
                            eprintln!("Apply permission mode: {}", mode_str);
                        }
                    }
                    Err(e) => return Err(CliError::InvalidPermissionMode(e.to_string())),
                },
                Err(e) => return Err(CliError::InvalidMode(e.to_string())),
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn creates_directory() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("test");

        let args = Args {
            directory: vec![dir.to_string_lossy().to_string()],
            verbose: false,
            mode: None,
        };

        let result = run(args);

        assert!(result.is_ok());
        assert!(dir.exists());
    }

    #[test]
    fn error_if_directory_exists() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("test");
        fs::create_dir(&dir).unwrap();

        let args = Args {
            directory: vec![dir.to_string_lossy().to_string()],
            verbose: false,
            mode: None,
        };

        let err = run(args).unwrap_err();

        matches!(err, CliError::FileExists(_));
    }

    #[test]
    fn invalid_mode() {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("test");

        let args = Args {
            directory: vec![dir.to_string_lossy().to_string()],
            verbose: false,
            mode: Some("not-octal".into()),
        };

        let err = run(args).unwrap_err();

        matches!(err, CliError::InvalidMode(_));
    }
}
