use std::process::Command;

/// Process information
#[derive(Debug, Clone)]
pub struct Process {
    pub pid: u32,
    pub name: String,
}

/// Find processes by name keyword
pub fn find_processes_by_name(keyword: &str) -> Result<Vec<Process>, String> {
    let output = Command::new("ps")
        .args(["aux"])
        .output()
        .map_err(|e| format!("Failed to execute ps: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("Command not found") || stderr.contains("no such file") {
            return Err("ps command not found. Please install ps.".to_string());
        }
        return Err(format!("ps command failed: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let keyword_lower = keyword.to_lowercase();

    let processes = stdout
        .lines()
        .skip(1) // Skip header line
        .filter_map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 11 {
                let pid = parts[1].parse::<u32>().ok()?;
                let name = parts[10].to_string();
                if name.to_lowercase().contains(&keyword_lower) {
                    Some(Process { pid, name })
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect();

    Ok(processes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_processes_by_name() {
        // Testing with a common process name
        let result = find_processes_by_name("sh");
        assert!(result.is_ok());
    }
}
