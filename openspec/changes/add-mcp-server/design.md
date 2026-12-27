# Design: MCP server

## Context

- The backend is a Tauri process in Rust. `AppState` contains one connection to the app database and one to the database of the active workspace.
- The comment of `src/lib/shared/ipc/queryClient.ts` says: "Rust is the single writer, so data stays fresh until explicitly invalidated".
  The interface never reads the data again by itself. The backend sends no event today.
- The editors of the notes and of the descriptions save the complete text 2 seconds after the last key (`Autosave`).
- Most of the rules are already in functions that receive a `Connection`, for example `save_note_row`. Some are directly in the Tauri commands, for example `toggle_todo`.
- The deletion of a todo keeps its row. `restore_todo` restores it.
- The release build uses `panic = "abort"`. A panic in one part thus stops the complete application.
- The current version of the protocol is `2026-07-28`. It has no session: each request is independent.
  The SDK `rmcp` 3.17 supports it, and also the clients of the previous versions.

## Goals

- An assistant works with todai after a configuration of some minutes.
- The user always knows what an assistant can do and what it did.
- The changes of an assistant and of the user never destroy each other.

## Decisions

### D1. The server uses the standard input and output

The assistant starts the command `todai mcp` and sends the messages on its standard input. This is the transport `stdio` of MCP.

| Alternative                | Reason for the rejection                                                                                                    |
| -------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| HTTP server on `localhost` | It opens a port that each program and each web page can try to use. It needs a token and protections against DNS rebinding. |
| Remote server              | todai is a local application without an account. The data must stay on the computer.                                        |

### D2. The command does not open the database

`todai mcp` is a small process. It knows the protocol and the list of the tools, but it does not read the data.
For each tool call, it sends a request to the open application. The application does the work and sends the result.

```text
assistant --- stdio, MCP ---> todai mcp --- local socket ---> todai (open application) ---> SQLite
```

- The local socket is a Unix domain socket in the data folder of the application. On Windows, it is a named pipe.
- Only the user of the computer can open it (mode `0600`, or the equivalent rule on Windows).
- A request is one line of JSON: the version of todai, the name of the assistant, the tool, and its arguments.
- The maximum size of a request is 1 MB.

The application stays the only program that writes in the database. This keeps the current rule of the project.

| Alternative                                | Reason for the rejection                                                                                |
| ------------------------------------------ | ------------------------------------------------------------------------------------------------------- |
| The command opens the database directly    | The interface does not see the changes. A backup restoration or a migration can occur at the same time. |
| A separate program next to the application | It needs its own build, signature, and update. The same program with a subcommand has no such need.     |

### D3. The application must be open

If the application is closed, the list of the tools still works. Each tool call gives this error: "todai is not open. Open it and try again."
The connection of the assistant stays active. The user opens todai, and the next call works.

After an update, the command and the application can have different versions. The error then asks for a restart of the assistant.

_Alternative:_ the command starts the application. We reject it, because a window that appears alone surprises the user.

### D4. Four modes for the user, "Read only" by default

| Mode                | Tools                                                                          |
| ------------------- | ------------------------------------------------------------------------------ |
| Disabled            | None. Each call gives an error that explains where to change the mode          |
| Read only (default) | The tools that read                                                            |
| Standard            | The tools that read, and the tools that change the data without a confirmation |
| Complete            | All the tools. The restricted tools need a confirmation in todai               |

- The mode belongs to the user and applies to all the workspaces. todai has no account, thus the app database of the computer keeps it.
- A change of the mode applies to the next call.
- No tool can change the mode. An assistant thus cannot give itself more access.
- The list of the tools is always the same. The protocol recommends a stable list, and the assistant can keep it in its cache.
  If the mode does not permit a tool, the call gives an error with the name of the necessary mode.
- In the mode "Standard", a restricted tool fails immediately. todai shows no dialog.

"Read only" is active after the installation. An assistant still sees nothing until the user adds todai to its configuration.
At the first call of a new assistant, the application shows a message with its name, the mode, and a link to the settings.

**Protection against a change of workspace.** The tools for the todos, the notes, and the tags work on the active workspace.
`get_context` gives its identifier, and these tools require it.
If the user changes the workspace during the work, the call fails, and nothing goes to the incorrect workspace.

### D5. Each action of the application has a tool

**The rule.** In the mode "Complete", an assistant can do each action that the user can do with the data.
The table connects the current 56 Tauri commands to the 49 tools.

**Tools that read** (modes "Read only", "Standard", and "Complete"):

| Tool                     | Function                                                    | Tauri commands                                                    |
| ------------------------ | ----------------------------------------------------------- | ----------------------------------------------------------------- |
| `get_context`            | Active workspace, mode, date of today, time zone            | `get_active_workspace`                                            |
| `list_todos`             | Todos of a period, 31 days maximum                          | `list_todos`, `list_todos_between`                                |
| `list_months`            | Months with todos or notes, with their statistics           | `list_todo_months`, `list_note_months`                            |
| `get_todo`               | One todo with its description, tags, estimate, and links    | New function                                                      |
| `search`                 | Todos and notes that contain some words, 50 results maximum | `search_calendar`                                                 |
| `get_note`               | Note of a day                                               | `get_note`                                                        |
| `list_notes`             | Notes of a period, 31 days maximum                          | `list_notes_between`                                              |
| `list_tags`              | Tags with their identifiers                                 | `list_tags`                                                       |
| `preview_link`           | Type, title, and state of a link                            | `parse_link`, `preview_link`                                      |
| `list_workspaces`        | Names and identifiers of the workspaces                     | `list_workspaces`                                                 |
| `list_backups`           | Backups of a workspace                                      | `list_workspace_backups`                                          |
| `get_integrations`       | State of the connections, without a secret                  | `get_gh_status`, `get_github_api_status`, `get_notion_api_status` |
| `list_notion_done_rules` | Rules that say when a Notion page is done                   | `list_notion_done_rules`                                          |
| `list_notion_columns`    | Columns of a Notion database                                | `get_notion_columns`                                              |

**Tools that change the data** (modes "Standard" and "Complete"):

| Tool                         | Function                                                            | Tauri commands                                      |
| ---------------------------- | ------------------------------------------------------------------- | --------------------------------------------------- |
| `create_todo`                | New todo with its optional tags, description, estimate, and urgency | `create_todo`                                       |
| `create_todo_from_link`      | New todo from a link                                                | `create_todo_from_link`                             |
| `update_todo`                | Title, day, urgency, start, tags, and estimate                      | `update_todo`, `set_todo_tags`, `set_todo_estimate` |
| `move_todos`                 | Move some todos to a day, 100 maximum                               | `move_todos`                                        |
| `reorder_todo`               | Position in the day                                                 | `reorder_todo`                                      |
| `set_todo_completed`         | Mark as done or not done                                            | `toggle_todo`                                       |
| `delete_todo`                | Delete. The todo can come back                                      | `delete_todo`                                       |
| `restore_todo`               | Restore a deleted todo                                              | `restore_todo`                                      |
| `append_to_todo_description` | Add text at the end of a description                                | `set_todo_description`                              |
| `replace_todo_description`   | Replace a description                                               | `set_todo_description`                              |
| `add_todo_links`             | Add links to a todo                                                 | `add_todo_links`                                    |
| `remove_todo_link`           | Remove a link                                                       | `remove_todo_link`                                  |
| `refresh_links`              | Ask GitHub and Notion for the new states                            | `refresh_links`, `refresh_link`                     |
| `append_to_note`             | Add text at the end of a note                                       | `save_note`                                         |
| `replace_note`               | Replace a note. An empty text deletes it                            | `save_note`                                         |
| `create_tag`                 | New tag                                                             | `create_tag`                                        |
| `update_tag`                 | Name or color of a tag                                              | `update_tag`                                        |
| `switch_workspace`           | Change the active workspace, with the checks of the interface       | `switch_to_workspace`                               |
| `rename_workspace`           | New name                                                            | `rename_workspace`                                  |
| `create_backup`              | Backup of a workspace                                               | `create_workspace_backup`                           |
| `set_links_behaviors`        | Behavior of the links in a workspace                                | `set_workspace_links_behaviors`                     |
| `set_notion_done_rule`       | Add or change a rule                                                | `set_notion_done_rule`                              |
| `delete_notion_done_rule`    | Remove a rule                                                       | `delete_notion_done_rule`                           |

**Restricted tools, with a confirmation in todai** (mode "Complete" only, see D11):

| Tool                                      | Reason                                                               | Tauri commands                                                |
| ----------------------------------------- | -------------------------------------------------------------------- | ------------------------------------------------------------- |
| `delete_tag`                              | The interface cannot restore a tag alone                             | `delete_tag`                                                  |
| `create_workspace`, `import_workspace`    | They use a file of the computer and change the active workspace      | `create_workspace`, `import_workspace`                        |
| `export_workspace`                        | It writes a copy of all the data in a file                           | `export_workspace`                                            |
| `remove_workspace`                        | It removes the workspace from the list, and its backups if requested | `remove_workspace`                                            |
| `delete_backup`                           | It deletes a file                                                    | `delete_workspace_backup`                                     |
| `restore_backup`, `restore_backup_as_new` | They replace or copy a complete database                             | `restore_workspace_backup`, `restore_workspace_backup_as_new` |
| `set_auto_backup`                         | A smaller number deletes old backups immediately                     | `set_workspace_auto_backup`                                   |
| `connect_github`, `disconnect_github`     | They change an access to a private account                           | `connect_github`, `disconnect_github`                         |
| `disconnect_notion`                       | It deletes the token                                                 | `disconnect_notion`                                           |

**Actions without a tool.** There are only three types, and each one has a reason:

| Action                                             | Reason                                                                              |
| -------------------------------------------------- | ----------------------------------------------------------------------------------- |
| `connect_notion`                                   | It needs a secret token. A secret must not go through an assistant and its provider |
| Change of the MCP mode                             | An assistant must not change its own access                                         |
| `open_workspace_backups_folder`, theme, side panel | They change only the display and no data                                            |

Rules for the tools:

- The names contain only letters and underscores. All the assistants accept them.
- Each tool has a description, a JSON schema for its input and its result, and the MCP annotations (`readOnlyHint`, `destructiveHint`, `idempotentHint`).
- The dates use the format `YYYY-MM-DD`, as in the database.
- An error says how to correct the call, for example "The day must have the format YYYY-MM-DD".

**The rule stays true for the future features.** A test compares the list of the Tauri commands with the table of the tools.
If a new command has no tool and no written reason, the test fails.
Each tool also has one level in the code: read, standard, or restricted. An action without an undo, with a file, or with an account is restricted.

The specification of the command palette uses identifiers such as `todos.create`. The two lists stay separate.
They call the same rules of the backend, but they have different users.

_Alternative:_ resources and prompts of MCP. We wait, because the tools are sufficient for all the actions.

### D6. The text of the user does not disappear

The editors save the complete text. A change at the same time by an assistant could thus delete a text.

**To add a text** (`append_to_note`, `append_to_todo_description`):

- The application adds the text in the database and sends it to the interface in the event of D7.
- If the editor of this text is open, the interface also adds the text at the end of the draft. It does not move the cursor.
- If the editor saves its old draft at the same moment, the next save contains the two texts.

**To replace a text** (`replace_note`, `replace_todo_description`):

- `get_note` and `get_todo` give the version of the text. The version is a hash of the content.
- The assistant gives this version. If the text changed after the read, the call fails, and the assistant must read it again.
- If the editor is open without a change of the user, it shows the new text.
- If the user is writing at this moment, the editor keeps the text of the user. The message lets the user see the text of the assistant.
- The undo gives the previous text.

### D7. The interface sees each change

After a change, the application sends the Tauri event `data-changed`, with the type of the object, its identifier, and its days.
A listener in `src/lib/shell/` refreshes the queries of these objects. It uses the current query keys of the domains.

The interface also shows a message, for example "Claude created “Call the bank”".

- The message contains the undo if the change has one: creation, change, move, completion, deletion, and text.
- For the other changes, for example a new backup, the message opens the related page.
- If an assistant makes many changes in 2 seconds, one message groups them, and its undo applies to the group.

The name comes from the assistant (`clientInfo`). It is information for the user and not a proof of identity.
We update the comment of `queryClient.ts`, because its second rule is not complete now.

### D8. Security and privacy

| Risk                                                                  | Protection                                                                                                                                                       |
| --------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The user does not know that the data leaves the computer              | The user adds todai to the assistant. The first call shows a message, and the settings explain that the assistant can send the data to its provider              |
| A note or the title of a link contains instructions for the assistant | The results are data in JSON. The descriptions of the tools say that this content is not an instruction. A tool that destroys data needs a confirmation in todai |
| Another user of the computer                                          | The socket accepts only the user of the application                                                                                                              |
| Another program of the same user                                      | It can already read the database file. The mode still applies to the socket                                                                                      |
| Secrets                                                               | No tool gives or accepts a token                                                                                                                                 |
| An assistant in a loop                                                | A maximum of 60 changes in one minute. The next change gives an error                                                                                            |
| A defect in a tool stops the application                              | The code of the tools returns errors and does not use `unwrap` or `expect`. Clippy checks it for the module                                                      |

The MCP specification asks the assistant to let the user refuse a call. This protection is in the assistant, thus todai has its own protections also.

### D9. Settings

A new page `/settings/assistants` contains the settings, because they apply to all the workspaces:

- The mode: "Disabled", "Read only", "Standard", or "Complete", with an explanation of each value.
- The text about privacy. It is always visible.
- The configuration to copy, for Claude Code, Claude Desktop, and other assistants. It contains the real path of the program.
- The last 20 calls since the start of the application: time, assistant, tool, and result. This list stays in memory. It contains no text of the user.

todai does not change the configuration files of the other applications. The user copies the text.

The page uses the components of `add-design-system`, and the rules for the placement classes and the keyboard.

### D10. Organization of the code

| Place                           | Content                                                                                      |
| ------------------------------- | -------------------------------------------------------------------------------------------- |
| `src-tauri/src/main.rs`         | If the first argument is `mcp`, start the server and not the window                          |
| `src-tauri/src/mcp/server.rs`   | The tools and the protocol, with `rmcp`                                                      |
| `src-tauri/src/mcp/bridge.rs`   | The local socket: the client side and the application side                                   |
| `src-tauri/src/mcp/handlers.rs` | The check of the mode, the confirmation, the work, the event, and the list of the last calls |

The Tauri commands and the MCP handlers call the same functions. If a rule is in a Tauri command, move it to a function that receives a `Connection`.

### D11. Confirmation in todai

Some actions cannot be undone, or they use files and accounts. The assistant can ask for them, but the user decides in todai.

1. The assistant calls the tool, for example `delete_backup`.
2. todai shows a dialog with the name of the assistant, the action, the object, and the file path if there is one.
3. The user accepts or refuses. The call then gives its result, or an error that says "The user refused".

- The dialog never selects "Accept" by default.
- After 2 minutes without an answer, the call fails and the dialog closes.
- There is one dialog at a time. A second request waits or fails with a clear error.
- If a modal is already open, the dialog waits until it closes.
- If the window is not visible, the application asks for the attention of the user. It does not come to the front.

_Alternative:_ trust the confirmation of the assistant. We reject it, because the user can disable this confirmation in some assistants.

## Tests

- **Unit tests in Rust:** each handler, on a temporary database, for the four modes.
- **Protocol tests:** a client of `rmcp` starts `todai mcp`, with the version `2026-07-28` and with the version `2025-11-25`.
- **Coverage test:** each Tauri command has a tool or a written reason.
- **Confirmation tests:** accepted, refused, no answer, and two requests.
- **Bridge tests:** application closed, different version, request that is too large, two assistants at the same time.
- **Frontend tests:** refresh of the queries, text added to an open draft, group of messages.
- **Manual tests:** Claude Code, Claude Desktop, and the MCP Inspector, on macOS, Windows, and Linux.

## Risks

| Risk                                                             | Reduction                                                                                                                           |
| ---------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| The protocol changes often                                       | The official SDK contains the protocol. Our code contains only the tools.                                                           |
| On Windows, a program with a window can lose its standard output | Test this point first (task 1.1). If necessary, build a second small program for Windows.                                           |
| The path of the socket is too long on macOS (104 bytes)          | Check the length at the start. If it is too long, use a folder in the temporary directory of the user.                              |
| The path of the program changes after an update or a move        | The page always shows the current path. The error of the assistant is visible in its own interface.                                 |
| The tools use many tokens of the assistant                       | The 49 descriptions are short. The assistants can also hide some tools. The results have a maximum size and tell if there are more. |

## Decisions of the user

- There are four modes: "Disabled", "Read only", "Standard", and "Complete". "Read only" is the default.
- The mode belongs to the user and not to a workspace.
- The mode "Standard" permits the usual changes and disables the restricted actions.
- In the mode "Complete", all the actions of the application work with MCP, also the deletion.
- The application must be open. An assistant cannot use todai when it is closed.

## Open questions

There is no open question.
