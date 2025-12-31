//! File opening utilities
//!
//! This module provides functions to open files and directories with the system's default application.

use magekit_core::error::Result;
use std::path::Path;
use std::process::Command;

/// Opens a file or directory with the system's default application
///
/// On macOS, this uses the `open` command.
/// On Linux, this uses `xdg-open`.
/// On Windows, this uses `start`.
pub fn open_with_default_app<P: AsRef<Path>>(path: P) -> Result<()> {
    let path = path.as_ref();

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| magekit_core::error::Error::Io(e))?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| magekit_core::error::Error::Io(e))?;
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(&["/C", "start", "", path.to_str().unwrap_or("")])
            .spawn()
            .map_err(|e| magekit_core::error::Error::Io(e))?;
    }

    Ok(())
}

/// Opens a file or directory in Finder (macOS only)
#[cfg(target_os = "macos")]
pub fn reveal_in_finder<P: AsRef<Path>>(path: P) -> Result<()> {
    let path = path.as_ref();

    Command::new("open")
        .arg("-R")
        .arg(path)
        .spawn()
        .map_err(|e| magekit_core::error::Error::Io(e))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_open_with_default_app() {
        // Create a temporary file
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("magekit_test.txt");
        fs::write(&test_file, "test content").unwrap();

        // This test just verifies the function doesn't panic
        // We can't easily test if the file actually opens
        let result = open_with_default_app(&test_file);
        assert!(result.is_ok());

        // Clean up
        let _ = fs::remove_file(&test_file);
    }
}
