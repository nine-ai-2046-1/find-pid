use std::process::Command;

/// Find processes using a specific port
pub fn find_processes_by_port(port: u16) -> Result<Vec<u32>, String> {
    let output = Command::new("lsof")
        .args(["-i", &format!(":{}", port), "-t"])
        .output()
        .map_err(|e| format!("Failed to execute lsof: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("Command not found") || stderr.contains("no such file") {
            return Err("lsof command not found. Please install lsof.".to_string());
        }
        // lsof returns non-zero when no processes found
        return Ok(vec![]);
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let pids = stdout
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok())
        .collect();

    Ok(pids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_processes_by_port_invalid_port() {
        // Testing with a port that likely has no processes
        let result = find_processes_by_port(1);
        assert!(result.is_ok());
    }
}
