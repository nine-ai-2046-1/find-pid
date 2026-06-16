mod cli;
mod error;
mod killer;
mod output;
mod port;
mod process;

use clap::Parser;
use cli::Cli;
use error::FindPidError;
use output::{display_error, display_info, display_processes, display_success};
use process::Process;

fn main() {
    let args = Cli::parse();

    // Show help if no arguments provided
    if !args.has_search_criteria() {
        Cli::parse_from(["find-pid", "--help"]);
    }

    // Collect processes from all search criteria
    let mut all_processes: Vec<Process> = Vec::new();

    // Search by port
    if let Some(port) = args.port {
        match port::find_processes_by_port(port) {
            Ok(pids) => {
                // Get process details for each PID
                for pid in pids {
                    if let Ok(processes) = get_process_by_pid(pid) {
                        all_processes.extend(processes);
                    }
                }
            }
            Err(e) => {
                display_error(&e);
                std::process::exit(1);
            }
        }
    }

    // Search by name
    if let Some(ref name) = args.name {
        match process::find_processes_by_name(name) {
            Ok(processes) => {
                all_processes.extend(processes);
            }
            Err(e) => {
                display_error(&e);
                std::process::exit(1);
            }
        }
    }

    // Remove duplicates
    all_processes.sort_by_key(|p| p.pid);
    all_processes.dedup_by_key(|p| p.pid);

    // Display found processes
    if all_processes.is_empty() {
        display_info("No processes found.");
        return;
    }

    display_processes(&all_processes);

    // Kill mode
    if args.kill {
        if args.yes {
            // Auto-approve
            match killer::kill_processes(&all_processes) {
                Ok(killed) => {
                    display_success(&format!("Killed {} processes", killed.len()));
                }
                Err(errors) => {
                    for (pid, error) in errors {
                        display_error(&format!("Failed to kill process {}: {}", pid, error));
                    }
                }
            }
        } else {
            // Ask for confirmation
            if killer::confirm_kill(&all_processes) {
                match killer::kill_processes(&all_processes) {
                    Ok(killed) => {
                        display_success(&format!("Killed {} processes", killed.len()));
                    }
                    Err(errors) => {
                        for (pid, error) in errors {
                            display_error(&format!("Failed to kill process {}: {}", pid, error));
                        }
                    }
                }
            } else {
                display_info("Kill cancelled.");
            }
        }
    }
}

/// Get process by PID (helper function)
fn get_process_by_pid(pid: u32) -> Result<Vec<Process>, FindPidError> {
    let output = std::process::Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "pid,comm"])
        .output()
        .map_err(|e| FindPidError::CommandError(format!("Failed to execute ps: {}", e)))?;

    if !output.status.success() {
        return Ok(vec![]);
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut processes = Vec::new();

    for line in stdout.lines().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            if let Ok(p) = parts[0].parse::<u32>() {
                processes.push(Process {
                    pid: p,
                    name: parts[1].to_string(),
                });
            }
        }
    }

    Ok(processes)
}
