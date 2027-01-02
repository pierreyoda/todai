# Tasks

Each section is one pull request. Do the sections in order.

## 1. Command and local socket

- [ ] 1.1 Test the standard input and output of the release build with a client, on macOS, Windows, and Linux.
- [ ] 1.2 Add the subcommand `mcp` in `main.rs`. It opens no window.
- [ ] 1.3 Add the local socket in `src-tauri/src/mcp/bridge.rs`, with the access of the user only and the limit of 1 MB.
- [ ] 1.4 Add the errors "application closed" and "different version".
- [ ] 1.5 Add the tests of the bridge.

## 2. Modes

- [ ] 2.1 Add the migration of the app database: the mode, "Read only" by default.
- [ ] 2.2 Add the Tauri command that changes the mode.
- [ ] 2.3 Give each tool its level: read, standard, or restricted.
- [ ] 2.4 Add the check of the mode and of the workspace identifier for each call.

## 3. Tools that read

- [ ] 3.1 Add `rmcp` and `schemars`. Set the minimum version of Rust.
- [ ] 3.2 Add the 22 tools that read (D5).
- [ ] 3.3 Add the schemas, the descriptions, and the annotations.
- [ ] 3.4 Add the protocol tests for the versions `2026-07-28` and `2025-11-25`.
- [ ] 3.5 Forbid `unwrap`, `expect`, and `panic` in the module with Clippy.
- [ ] 3.6 Add the message for the first call of an assistant.

## 4. Refresh of the interface

- [ ] 4.1 Send the event `data-changed` after each change of an assistant.
- [ ] 4.2 Add the listener in `src/lib/shell/`. Refresh the queries of the changed objects.
- [ ] 4.3 Add the received text to the draft if the editor is open.
- [ ] 4.4 Correct the comment of `src/lib/shared/ipc/queryClient.ts`.

## 5. Tools for the tickets, the notes, the tags, the sprints, and the chantiers

- [ ] 5.1 Move the rules that are in the Tauri commands to functions that receive a `Connection`, for example `toggle_ticket`.
- [ ] 5.2 Add the tools for the tickets and their links.
- [ ] 5.3 Add the tools for the notes, the descriptions, and the tags, with the version of the text (D6).
- [ ] 5.4 Add the tools for the sprints, the chantiers, the recap, and the suggestions.
- [ ] 5.5 Add the limit of 60 changes in one minute.
- [ ] 5.6 Add the messages with the undo, and their groups.

## 6. Tools for the workspaces, the backups, the team, and the integrations

- [ ] 6.1 Add the confirmation dialog of D11, with its time limit.
- [ ] 6.2 Add the tools for the workspaces. `switch_workspace` uses the checks of the interface.
- [ ] 6.3 Add the tools for the backups.
- [ ] 6.4 Add the tools for GitHub, Notion, and the behavior of the links.
- [ ] 6.5 Add `delete_tag`, `delete_sprint`, and `delete_chantier`, with their confirmation.
- [ ] 6.6 Add the coverage test: each Tauri command has a tool or a written reason.
- [ ] 6.7 Add the tools for the team. The dialog of `push_team` shows the changes.
- [ ] 6.8 Add the coverage rule to `ARCHITECTURE.md`.

## 7. Settings

- [ ] 7.1 Add the page `/settings/assistants` and its link in the side panel, with the four modes, the list of the actions of each mode, and the privacy text.
- [ ] 7.2 Add the configurations to copy for Claude Code, Claude Desktop, and the other assistants.
- [ ] 7.3 Add the list of the last 20 calls.

## 8. Final checks

- [ ] 8.1 Test the four examples of `proposal.md` with Claude Code and Claude Desktop.
- [ ] 8.2 Test the server with the MCP Inspector.
- [ ] 8.3 Write a note that contains instructions for an assistant. Check that todai loses no data.
- [ ] 8.4 Add the section "AI assistants" to `README.md`, with the privacy information.
- [ ] 8.5 After the release, merge the delta specification into `openspec/specs/mcp-server/`. Move this folder to `openspec/changes/archive/`.
