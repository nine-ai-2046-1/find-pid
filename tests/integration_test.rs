use std::process::Command;

/// Helper function to run find-pid command
fn run_find_pid(args: &[&str]) -> (String, String, bool) {
    let output = Command::new("./target/debug/find-pid")
        .args(args)
        .current_dir("/Users/raymondnodejs20/Documents/test-2046/find-pid")
        .output()
        .expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let success = output.status.success();

    (stdout, stderr, success)
}

#[test]
fn test_help_message() {
    let (stdout, _, _) = run_find_pid(&["--help"]);
    assert!(stdout.contains("Find processes by port or name"));
    assert!(stdout.contains("--port"));
    assert!(stdout.contains("--name"));
    assert!(stdout.contains("--kill"));
    assert!(stdout.contains("--yes"));
}

#[test]
fn test_no_arguments() {
    let (stdout, _, _) = run_find_pid(&[]);
    assert!(stdout.contains("Find processes by port or name"));
}

#[test]
fn test_invalid_argument() {
    let (_, stderr, _) = run_find_pid(&["--invalid"]);
    assert!(stderr.contains("unexpected argument"));
}

#[test]
fn test_find_by_port() {
    let (stdout, _, _) = run_find_pid(&["-p", "8080"]);
    // Should either show processes or "No processes found"
    assert!(stdout.contains("No processes found") || stdout.contains("  "));
}

#[test]
fn test_find_by_name() {
    let (stdout, _, _) = run_find_pid(&["-n", "sh"]);
    // Should show processes or "No processes found"
    assert!(stdout.contains("No processes found") || stdout.contains("  "));
}

#[test]
fn test_find_by_port_and_name() {
    let (stdout, _, _) = run_find_pid(&["-p", "8080", "-n", "node"]);
    // Should show processes or "No processes found"
    assert!(stdout.contains("No processes found") || stdout.contains("  "));
}

#[test]
fn test_kill_flag_without_port_or_name() {
    // Should show help when no search criteria provided
    let (stdout, _, _) = run_find_pid(&["-k"]);
    assert!(stdout.contains("Find processes by port or name"));
}
