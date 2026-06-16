use colored::*;

use crate::process::Process;

/// Display a list of processes with colored output
pub fn display_processes(processes: &[Process]) {
    if processes.is_empty() {
        println!("{}", "No processes found.".yellow());
        return;
    }

    for process in processes {
        println!(
            "{}  {}",
            format!("{:>8}", process.pid).cyan(),
            process.name.green()
        );
    }
}

/// Display a single process
pub fn display_process(process: &Process) {
    println!(
        "{}  {}",
        format!("{:>8}", process.pid).cyan(),
        process.name.green()
    );
}

/// Display error message
pub fn display_error(message: &str) {
    eprintln!("{} {}", "Error:".red().bold(), message);
}

/// Display success message
pub fn display_success(message: &str) {
    println!("{} {}", "✓".green().bold(), message);
}

/// Display info message
pub fn display_info(message: &str) {
    println!("{} {}", "ℹ".blue().bold(), message);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_processes_empty() {
        let processes = vec![];
        display_processes(&processes);
    }

    #[test]
    fn test_display_process() {
        let process = Process {
            pid: 1234,
            name: "test".to_string(),
        };
        display_process(&process);
    }
}
