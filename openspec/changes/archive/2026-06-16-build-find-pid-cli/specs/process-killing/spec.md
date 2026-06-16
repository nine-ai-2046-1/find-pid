## ADDED Requirements

### Requirement: Kill processes with confirmation
The system SHALL kill found processes after user confirmation.

#### Scenario: Kill processes with -k flag
- **WHEN** user runs `find-pid -p 8080 -k`
- **THEN** system displays found processes and asks for confirmation before killing

#### Scenario: User confirms kill
- **WHEN** system asks for confirmation and user types "y" or "yes"
- **THEN** system kills all found processes

#### Scenario: User declines kill
- **WHEN** system asks for confirmation and user types "n" or "no"
- **THEN** system does not kill any processes

### Requirement: Auto-approve kill with -y flag
The system SHALL skip confirmation when -y flag is provided.

#### Scenario: Auto-approve kill
- **WHEN** user runs `find-pid -p 8080 -k -y`
- **THEN** system kills all found processes without asking for confirmation

### Requirement: Kill processes by name with -n flag
The system SHALL support killing processes found by name keyword.

#### Scenario: Kill processes by name
- **WHEN** user runs `find-pid -n "node" -k`
- **THEN** system displays found processes and asks for confirmation before killing

### Requirement: Combined port and name search with kill
The system SHALL support OR logic when both -p and -n are provided with -k.

#### Scenario: Kill processes matching port OR name
- **WHEN** user runs `find-pid -p 8080 -n "node" -k`
- **THEN** system finds processes using port 8080 OR with "node" in name, displays them, and asks for confirmation

### Requirement: Display processes before killing
The system SHALL display all processes that will be killed before asking for confirmation.

#### Scenario: Show processes before kill
- **WHEN** user runs `find-pid -p 8080 -k`
- **THEN** system displays list of processes with PID and name before asking for confirmation

### Requirement: Handle kill permission errors
The system SHALL handle permission errors gracefully.

#### Scenario: Permission denied when killing
- **WHEN** system tries to kill a process without sufficient permissions
- **THEN** system displays error message suggesting to use sudo
