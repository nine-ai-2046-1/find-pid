use std::process::Command;

use dialoguer::Confirm;

use crate::process::Process;

/// Kill a process by PID
pub fn kill_process(pid: u32) -> Result<(), String> {
    let output = Command::new("kill")
        .arg(pid.to_string())
        .output()
        .map_err(|e| format!("Failed to execute kill command: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("Operation not permitted") {
            return Err(format!(
                "Permission denied to kill process {}. Try using sudo.",
                pid
            ));
        }
        return Err(format!("Failed to kill process {}: {}", pid, stderr));
    }

    Ok(())
}

/// Kill multiple processes
pub fn kill_processes(processes: &[Process]) -> Result<Vec<u32>, Vec<(u32, String)>> {
    let mut killed = Vec::new();
    let mut errors = Vec::new();

    for process in processes {
        match kill_process(process.pid) {
            Ok(()) => killed.push(process.pid),
            Err(e) => errors.push((process.pid, e)),
        }
    }

    if errors.is_empty() {
        Ok(killed)
    } else {
        Err(errors)
    }
}

/// Ask user for confirmation before killing processes
pub fn confirm_kill(processes: &[Process]) -> bool {
    if processes.is_empty() {
        return false;
    }

    println!("\nProcesses to kill:");
    for process in processes {
        println!("  {:>8}  {}", process.pid, process.name);
    }

    Confirm::new()
        .with_prompt("Do you want to kill these processes?")
        .default(false)
        .interact()
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kill_process_invalid_pid() {
        // Testing with invalid PID (should fail gracefully)
        let result = kill_process(999999999);
        assert!(result.is_err());
    }

    #[test]
    fn test_confirm_kill_empty_processes() {
        let processes = vec![];
        let result = confirm_kill(&processes);
        assert!(!result);
    }
}
