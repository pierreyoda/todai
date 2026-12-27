# Add an MCP server

## Why

Many users work with an AI assistant all day, for example Claude or Cursor.
The assistant cannot see the tickets and the notes of todai. The user copies the text between the two applications.

The [Model Context Protocol](https://modelcontextprotocol.io/specification/2026-07-28) (MCP) is an open standard for this need.
An application gives tools, and each compatible assistant can use them. One development thus works with many assistants.

Some examples for the user:

- "What did I complete last week? Write a summary."
- "Create a ticket for each action of this meeting report."
- "Move to Monday the tickets of today that are not completed."
- "Add this decision to my note of today."

## What changes

- todai contains an MCP server. The assistant starts it with the command `todai mcp`.
- The user selects one of four modes: "Disabled", "Read only", "Standard", or "Complete". "Read only" is the default.
- In the mode "Read only", the assistant can read and search the data.
- In the mode "Standard", the assistant can also do the usual changes, for example on the tickets, the sprints, and the notes.
- In the mode "Complete", the assistant can do each action that the user can do with the data.
- The actions that cannot be undone or that publish data need a confirmation in todai.
- The interface shows each change of an assistant immediately, with the name of the assistant, and an undo if possible.
- A settings page contains the mode and the instructions to connect an assistant.
- Each new feature must give its actions to the assistants. A test checks this rule.

## Out of scope

- todai as an MCP client, which would use the tools of other servers.
- Access from another computer, a network port, or a user account.
- An assistant inside todai, or a call from todai to an AI model.
- Secrets: an assistant cannot give or read a token. The user connects Notion in todai.
- Actions that change only the display, for example the theme.
- Work while the application is closed. See the decision D3 of `design.md`.
- The MCP resources, prompts, and tasks.

## Impact

- **Specifications:** one new capability, `mcp-server`.
- **Backend:** a new module `src-tauri/src/mcp/`, a new subcommand in `main.rs`, and one migration of the app database.
- **Frontend:** the interface listens for the changes that it did not make. Today it supposes that no other program changes the data.
- **Dependencies:** the official Rust SDK, `rmcp` (Apache-2.0), and `schemars`. The project must build with Rust 1.88 or later.
- **Privacy:** a connected assistant can send the tickets and the notes to its provider. The settings say this clearly.
- **Existing users:** no change until they add todai to the configuration of an assistant.
