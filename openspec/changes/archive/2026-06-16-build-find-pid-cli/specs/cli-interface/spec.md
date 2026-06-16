## ADDED Requirements

### Requirement: CLI argument parsing with clap
The system SHALL use clap for parsing command-line arguments.

#### Scenario: Parse -p flag
- **WHEN** user runs `find-pid -p 8080`
- **THEN** system parses port number 8080 from arguments

#### Scenario: Parse -n flag
- **WHEN** user runs `find-pid -n "node"`
- **THEN** system parses keyword "node" from arguments

#### Scenario: Parse -k flag
- **WHEN** user runs `find-pid -p 8080 -k`
- **THEN** system enables kill mode

#### Scenario: Parse -y flag
- **WHEN** user runs `find-pid -p 8080 -k -y`
- **THEN** system enables auto-approve mode

### Requirement: Show help when no arguments
The system SHALL display help message when no arguments are provided.

#### Scenario: No arguments provided
- **WHEN** user runs `find-pid` without any arguments
- **THEN** system displays usage information and available options

### Requirement: Show help with --help flag
The system SHALL display help message when --help flag is provided.

#### Scenario: Help flag provided
- **WHEN** user runs `find-pid --help`
- **THEN** system displays detailed help information

### Requirement: Handle invalid arguments
The system SHALL display error message for invalid arguments.

#### Scenario: Invalid flag provided
- **WHEN** user runs `find-pid --invalid`
- **THEN** system displays error message about unknown flag

### Requirement: Colored output format
The system SHALL display output with colors for better readability.

#### Scenario: Display PID in fixed width
- **WHEN** system displays process information
- **THEN** PID is displayed with fixed width (8 characters) in one color

#### Scenario: Display process name
- **WHEN** system displays process information
- **THEN** process name is displayed in a different color

### Requirement: Error handling with details
The system SHALL display detailed error messages.

#### Scenario: Command execution error
- **WHEN** system fails to execute lsof or ps command
- **THEN** system displays detailed error message with the cause

#### Scenario: Process not found
- **WHEN** system cannot find any matching processes
- **THEN** system displays "No processes found" message

### Requirement: Combined port and name search
The system SHALL support OR logic when both -p and -n are provided.

#### Scenario: Search by port OR name
- **WHEN** user runs `find-pid -p 8080 -n "node"`
- **THEN** system finds processes using port 8080 OR with "node" in name
