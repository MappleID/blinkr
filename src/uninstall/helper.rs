//! A hidden PowerShell that deletes one file after a process has exited.

use std::{
    env,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

use super::failure;
use crate::types::AppError;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Fixed text: the path and process id arrive as environment variables, so
/// nothing in them is ever read as script. Retries while the file is locked.
const SCRIPT: &str = "$ErrorActionPreference = 'SilentlyContinue'; \
    Wait-Process -Id ([int]$env:BLINKR_PID); \
    foreach ($try in 1..50) { \
    if (-not (Test-Path -LiteralPath $env:BLINKR_EXE -PathType Leaf)) { break }; \
    Remove-Item -LiteralPath $env:BLINKR_EXE -Force; \
    Start-Sleep -Milliseconds 200 }";

/// Starts the helper. It deletes `file` once process `pid` is gone.
pub(super) fn delete_after_exit(file: &Path, pid: u32) -> Result<Child, AppError> {
    let system = env::var_os("SystemRoot")
        .map(|root| PathBuf::from(root).join("System32"))
        .ok_or_else(|| AppError::Uninstall("SystemRoot is not set".to_owned()))?;
    // A full path, so no look-alike beside the program can be run instead.
    Command::new(system.join(r"WindowsPowerShell\v1.0\powershell.exe"))
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .env("BLINKR_EXE", file)
        .env("BLINKR_PID", pid.to_string())
        // One inherited from PowerShell 7 stops the built-in modules loading.
        .env_remove("PSModulePath")
        // Not the program's folder, which would then be held open.
        .current_dir(&system)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|error| failure("could not start the clean-up helper", error))
}

#[cfg(test)]
mod tests {
    use std::{fs, process, thread, time::Duration};

    use super::*;

    #[test]
    fn deletes_only_that_file_and_only_after_the_process_exits() {
        let dir = env::temp_dir().join(format!("blinkr-helper-{}", process::id()));
        fs::create_dir_all(&dir).unwrap();
        // Characters that would break a command line or a wildcard match.
        let target = dir.join("bl 'in' & kr $x `y %TEMP% [1] é漢.exe");
        let neighbour = dir.join("bl 'in' & kr $x `y %TEMP% 1 é漢.exe");
        fs::write(&target, "dummy").unwrap();
        fs::write(&neighbour, "dummy").unwrap();

        // Stands in for Blinkr: runs until its input is closed.
        let mut owner = Command::new("cmd")
            .args(["/c", "set /p line="])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let mut helper = delete_after_exit(&target, owner.id()).unwrap();
        thread::sleep(Duration::from_secs(3));
        assert!(target.exists(), "deleted while the owner was running");

        drop(owner.stdin.take());
        owner.wait().unwrap();
        assert!(helper.wait().unwrap().success());
        assert!(!target.exists());
        assert!(neighbour.exists());
        fs::remove_dir_all(dir).unwrap();
    }
}
