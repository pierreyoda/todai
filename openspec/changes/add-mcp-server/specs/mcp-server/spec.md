# MCP server

## ADDED Requirements

### Requirement: Connection of an assistant

The application SHALL contain an MCP server that an assistant starts with the command `todai mcp`.
The server SHALL support the version `2026-07-28` of the protocol and the assistants that use the version `2025-11-25`.
The server SHALL open no network port.

#### Scenario: First connection

- WHEN an assistant starts `todai mcp` and asks for the list of the tools
- THEN the server gives all the tools with their descriptions and their schemas
- AND no window opens

#### Scenario: Two assistants

- WHEN two assistants are connected at the same time
- THEN each one gets the answers to its own calls

#### Scenario: Application closed

- WHEN the application is closed and the assistant calls a tool
- THEN the server gives an error that asks the user to open todai
- AND the connection stays active

#### Scenario: Application opened again

- WHEN the user opens the application after this error and the assistant calls the tool again
- THEN the call succeeds without a restart of the assistant

#### Scenario: Different version

- WHEN the command and the open application have different versions
- THEN the server gives an error that asks for a restart of the assistant

### Requirement: Modes

The application SHALL let the user select the mode "Disabled", "Read only", "Standard", or "Complete" for all the assistants.
The mode SHALL be "Read only" until the user changes it.

#### Scenario: Default

- WHEN the user has not changed the mode and a connected assistant calls `list_tickets`
- THEN the call succeeds

#### Scenario: Change in the mode "Read only"

- WHEN the mode is "Read only" and an assistant calls `create_ticket`
- THEN the call fails and the error explains where the user can change the mode
- AND the application creates no ticket

#### Scenario: Usual change in the mode "Standard"

- WHEN the mode is "Standard" and an assistant calls `create_ticket`
- THEN the application creates the ticket

#### Scenario: Restricted action in the mode "Standard"

- WHEN the mode is "Standard" and an assistant calls `delete_backup`
- THEN the call fails immediately and the error gives the necessary mode
- AND todai shows no dialog and changes no data

#### Scenario: Disabled

- WHEN the user selects "Disabled" while an assistant is connected
- THEN each next call fails and gives no data

#### Scenario: All the workspaces

- WHEN the user selects a mode and then opens another workspace
- THEN the mode does not change

#### Scenario: Mode and assistant

- WHEN an assistant looks at the list of the tools
- THEN no tool changes the mode

#### Scenario: First call of an assistant

- WHEN a new assistant calls a tool for the first time
- THEN the application shows a message with its name, the mode, and a link to the settings

### Requirement: Complete coverage

In the mode "Complete", the server SHALL give a tool for each action that the user can do with the data.
An action without a tool SHALL have a written reason.

#### Scenario: New feature

- WHEN a developer adds a Tauri command without a tool and without a reason
- THEN the backend tests fail and give the name of the command

#### Scenario: Secret

- WHEN an assistant wants to connect Notion
- THEN no tool accepts the token
- AND the result of `get_integrations` says that the user must do this in todai

### Requirement: Confirmation of the actions without an undo

The application SHALL ask the user before an action of an assistant that has no undo, or that uses a file or an account.

#### Scenario: Accept

- WHEN the mode is "Complete", an assistant calls `delete_backup`, and the user accepts in todai
- THEN the application deletes the backup and the call succeeds

#### Scenario: Refuse

- WHEN the mode is "Complete", an assistant calls `remove_workspace`, and the user refuses
- THEN the application changes no data
- AND the error says that the user refused

#### Scenario: No answer

- WHEN the user does not answer in 2 minutes
- THEN the call fails and the dialog closes
- AND the application changes no data

#### Scenario: Content of the dialog

- WHEN the dialog appears
- THEN it shows the name of the assistant, the action, the object, and the file path if there is one

#### Scenario: Push to the team

- WHEN the mode is "Complete" and an assistant calls `push_team`
- THEN the dialog shows the changes to publish
- AND todai publishes nothing until the user accepts

### Requirement: Data from Notion and from the team

The tools SHALL apply the same limits as the interface to the data that comes from Notion.
The changes of an assistant SHALL stay on the computer until a push.

#### Scenario: Value from Notion

- WHEN an assistant changes the title of a sprint that comes from Notion
- THEN the call fails and the error gives the address of the page

#### Scenario: Change in a team workspace

- WHEN an assistant changes a ticket in the workspace of a team
- THEN the change is in the list of the changes to push
- AND the team files do not change

#### Scenario: Pull in progress

- WHEN an assistant changes a ticket during a pull
- THEN the pull keeps this change, as a change of the user

### Requirement: Correct workspace

The tools for the tickets, the notes, the tags, the sprints, and the chantiers SHALL work only on the active workspace.
Each of these tools SHALL require the identifier of this workspace.

#### Scenario: Context

- WHEN an assistant calls `get_context`
- THEN the result contains the name and the identifier of the active workspace, and the mode
- AND it contains the date of today and the time zone

#### Scenario: Change of workspace during the work

- WHEN the user changes the active workspace and the assistant calls a tool with the previous identifier
- THEN the call fails
- AND the application changes no data

#### Scenario: No active workspace

- WHEN the application has no usable workspace and an assistant calls a tool
- THEN the error explains that no workspace is open

### Requirement: Read the data

The server SHALL let an assistant read and search the tickets, the notes, and the tags.

#### Scenario: Tickets of a period

- WHEN the assistant calls `list_tickets` for 7 days
- THEN the result contains the tickets that are not deleted, by day and in their order

#### Scenario: Period that is too long

- WHEN the assistant calls `list_tickets` for more than 31 days
- THEN the call fails and the error gives the limit

#### Scenario: Search

- WHEN the assistant calls `search` with "reunion"
- THEN the result contains the ticket "Réunion d'équipe"

#### Scenario: Too many results

- WHEN more than 50 objects match a search
- THEN the result contains the 50 best results and says that there are more

#### Scenario: Day without a note

- WHEN the assistant calls `get_note` for a day without a note
- THEN the result is empty and is not an error

### Requirement: Change the tickets

The server SHALL let an assistant create, change, complete, move, delete, and restore a ticket. It SHALL also let an assistant create and change a sprint and a chantier.
The server SHALL apply the same rules as the interface.

#### Scenario: Create

- WHEN the assistant calls `create_ticket` with a title and a day
- THEN the ticket is the last one of this day

#### Scenario: Invalid value

- WHEN the assistant gives an empty title, an incorrect day, or an unknown tag
- THEN the call fails and explains the correction
- AND the application changes no data

#### Scenario: Move

- WHEN the assistant changes the day of a ticket with `update_ticket`
- THEN the ticket is the last one of the new day

#### Scenario: Delete and restore

- WHEN the assistant deletes a ticket and then restores it
- THEN the ticket comes back with its tags and its links

### Requirement: Change text without a loss

The server SHALL let an assistant add text to a note or a description, or replace it.
An assistant SHALL never delete a text that the user is writing or that the assistant did not read.

#### Scenario: Day without a note

- WHEN the assistant adds text to a day without a note
- THEN the application creates the note with this text

#### Scenario: Note open in the editor

- WHEN the user writes a note and an assistant adds text to the same note
- THEN the saved note contains the text of the user and the text of the assistant
- AND the cursor does not move

#### Scenario: Replace a note

- WHEN the assistant reads a note and replaces it, and the note did not change between the two calls
- THEN the note contains the new text
- AND the undo gives the previous text

#### Scenario: Note changed after the read

- WHEN the user changes a note after the read of the assistant, and the assistant replaces it
- THEN the call fails and the note keeps the text of the user

#### Scenario: User who writes

- WHEN the user writes in the editor and an assistant replaces the same note
- THEN the editor keeps the text of the user
- AND a message lets the user see the text of the assistant

### Requirement: Visible changes

The application SHALL show each change of an assistant in the interface, without an action of the user.
The application SHALL show a message with the name of the assistant.

#### Scenario: Ticket created by an assistant

- WHEN an assistant creates a ticket for the day that is visible
- THEN the ticket appears in the list
- AND a message gives the name of the assistant and the title of the ticket

#### Scenario: Undo

- WHEN the user selects the undo in the message of a creation, a change, a completion, or a deletion
- THEN the ticket has its previous state

#### Scenario: Many changes

- WHEN an assistant changes 10 tickets in 2 seconds
- THEN the application shows one message for the group
- AND its undo applies to the 10 tickets

#### Scenario: Last calls

- WHEN the user opens the settings page of the assistants
- THEN the page shows the last 20 calls with the time, the assistant, the tool, and the result
- AND it shows no text of a ticket or a note

### Requirement: Protection of the user

The server SHALL give no secret and SHALL accept no secret.
The application SHALL limit the changes of the assistants to 60 in one minute.

#### Scenario: Token

- WHEN an assistant calls any tool
- THEN the result contains no token of GitHub or Notion

#### Scenario: Too many changes

- WHEN the assistants made 60 changes in one minute
- THEN the next change fails and the error gives the time to wait
- AND the tools that read still work

#### Scenario: Other user of the computer

- WHEN another user of the computer tries to open the local socket
- THEN the operating system refuses the connection

#### Scenario: Incorrect request

- WHEN the local socket receives a request that is not valid or is larger than 1 MB
- THEN the application refuses it and continues to work

### Requirement: Settings of the assistants

The settings SHALL contain a page that changes the mode, explains it, and gives the configuration to copy.

#### Scenario: Privacy information

- WHEN the user opens the page
- THEN the page says that a connected assistant can send the tickets and the notes to its provider

#### Scenario: Copy the configuration

- WHEN the user selects an assistant in the page and copies the configuration
- THEN the text contains the correct path of the program on this computer

#### Scenario: Keyboard only

- WHEN the user has no mouse
- THEN the user can change the mode and copy the configuration
