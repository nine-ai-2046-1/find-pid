## 1. Project Setup

- [x] 1.1 Initialize Rust project with `cargo init`
- [x] 1.2 Add dependencies to Cargo.toml (clap, dialoguer, colored)
- [x] 1.3 Create module structure (cli.rs, port.rs, process.rs, killer.rs, output.rs, error.rs)

## 2. CLI Interface

- [x] 2.1 Define CLI arguments with clap derive macros in cli.rs
- [x] 2.2 Implement help message display
- [x] 2.3 Handle invalid arguments and show error messages

## 3. Port Finding

- [x] 3.1 Implement lsof command execution in port.rs
- [x] 3.2 Parse lsof output to extract PIDs
- [x] 3.3 Handle lsof command not available error

## 4. Process Finding

- [x] 4.1 Implement ps command execution in process.rs
- [x] 4.2 Parse ps output to extract PID and name
- [x] 4.3 Implement keyword filtering (case-insensitive)
- [x] 4.4 Handle ps command not available error

## 5. Process Killing

- [x] 5.1 Implement kill logic in killer.rs
- [x] 5.2 Add confirmation prompt with dialoguer
- [x] 5.3 Implement auto-approve with -y flag
- [x] 5.4 Display processes before killing
- [x] 5.5 Handle permission errors gracefully

## 6. Output Formatting

- [x] 6.1 Implement colored output in output.rs
- [x] 6.2 Format PID with fixed width (8 chars)
- [x] 6.3 Format process name with color

## 7. Error Handling

- [x] 7.1 Define error types in error.rs
- [x] 7.2 Implement detailed error messages
- [x] 7.3 Handle "No processes found" case

## 8. Integration

- [x] 8.1 Connect all modules in main.rs
- [x] 8.2 Implement OR logic for combined -p and -n
- [x] 8.3 Test with real processes

## 9. Documentation

- [x] 9.1 Write README.md (English with emoji)
- [x] 9.2 Write README-HK.md (Cantonese with emoji)

## 10. Testing

- [x] 10.1 Write integration tests
- [x] 10.2 Test port finding functionality
- [x] 10.3 Test process finding functionality
- [x] 10.4 Test process killing functionality
- [x] 10.5 Test error handling
