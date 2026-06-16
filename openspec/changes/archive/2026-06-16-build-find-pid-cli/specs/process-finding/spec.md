## ADDED Requirements

### Requirement: Find processes by name keyword
The system SHALL find all processes whose name contains the specified keyword.

#### Scenario: Find processes with keyword "node"
- **WHEN** user runs `find-pid -n "node"`
- **THEN** system displays all processes with "node" in their name

#### Scenario: No processes found with keyword
- **WHEN** user runs `find-pid -n "nonexistent"` and no processes match
- **THEN** system displays "No processes found" message

#### Scenario: Case-insensitive search
- **WHEN** user runs `find-pid -n "Node"`
- **THEN** system finds processes with "node", "Node", "NODE", etc. in their name

### Requirement: Process finding uses ps command
The system SHALL use the `ps` command to find processes by name.

#### Scenario: ps command execution
- **WHEN** system needs to find processes by name
- **THEN** system executes `ps aux` and filters by keyword

#### Scenario: ps command not available
- **WHEN** system tries to execute ps but it's not available
- **THEN** system displays error message about missing ps command
