## ADDED Requirements

### Requirement: Find processes by port number
The system SHALL find all processes using a specified port number.

#### Scenario: Find processes on port 8080
- **WHEN** user runs `find-pid -p 8080`
- **THEN** system displays all processes using port 8080 with PID and name

#### Scenario: No processes found on port
- **WHEN** user runs `find-pid -p 99999` and no processes use that port
- **THEN** system displays "No processes found" message

#### Scenario: Invalid port number
- **WHEN** user runs `find-pid -p abc`
- **THEN** system displays error message about invalid port number

### Requirement: Port finding uses lsof command
The system SHALL use the `lsof` command to find processes by port.

#### Scenario: lsof command execution
- **WHEN** system needs to find processes on a port
- **THEN** system executes `lsof -i :<port> -t` to get PIDs

#### Scenario: lsof command not available
- **WHEN** system tries to execute lsof but it's not installed
- **THEN** system displays error message about missing lsof command
