## ADDED Requirements

### Requirement: Open the palette

The application SHALL open the palette with Command and P on macOS, and with Control and P on other systems.

#### Scenario: Shortcut

- GIVEN a page of the application
- WHEN the user presses the shortcut
- THEN the palette opens above the page, with the focus in its search field

#### Scenario: Shortcut in a text field

- GIVEN the focus in the editor of a note
- WHEN the user presses the shortcut
- THEN the palette opens, and the text of the note does not change

#### Scenario: Side panel

- WHEN the user clicks "Search" in the side panel
- THEN the palette opens

#### Scenario: Collapsed side panel

- GIVEN a collapsed side panel
- THEN the row "Search" shows its icon, and its tooltip shows the shortcut

#### Scenario: Different window above the page

- GIVEN the window of a ticket above the page
- WHEN the user presses the shortcut
- THEN the palette does not open

#### Scenario: Print window

- WHEN the user presses the shortcut, also when the palette does not open
- THEN the print window of the system does not open

#### Scenario: No workspace

- GIVEN no workspace in the application
- WHEN the user presses the shortcut
- THEN the palette does not open

### Requirement: Close the palette

The application SHALL close the palette and put the focus back at its previous position.

#### Scenario: Close without a selection

- WHEN the user presses Escape, presses the shortcut again, or clicks the background
- THEN the palette closes, and the focus goes back to its previous position

#### Scenario: Open again

- GIVEN a palette that the user closed with a text in its field
- WHEN the user opens the palette
- THEN the field is empty

### Requirement: Content before a search

The palette SHALL show the last items of the workspace, and then the pages, while its field is empty.

#### Scenario: Last items

- GIVEN a ticket, a sprint, and a chantier that the user opened
- WHEN the user opens the palette
- THEN the group "Recent" shows them, with the last one first

#### Scenario: Limit

- GIVEN 10 items that the user opened
- WHEN the user opens the palette
- THEN the group "Recent" shows the last 5 items

#### Scenario: Current page

- GIVEN the page of a sprint
- WHEN the user opens the palette
- THEN the group "Recent" does not contain this sprint

#### Scenario: Deleted item

- GIVEN a ticket in the last items
- WHEN the user deletes this ticket
- THEN the group "Recent" does not contain it

#### Scenario: Different workspace

- WHEN the user changes to a different workspace
- THEN the group "Recent" shows only the items of this workspace

#### Scenario: Nothing opened

- GIVEN a new workspace
- WHEN the user opens the palette
- THEN the palette shows only the pages

### Requirement: Search in the workspace

The palette SHALL find the tickets, the chantiers, the sprints, the notes, the people, the pages, and the actions.
It SHALL ignore accents and uppercase. Each typed word SHALL be the start of a word of the result.

#### Scenario: Results in groups

- GIVEN a ticket "Export the invoices" and a chantier "Invoicing for partners"
- WHEN the user types "invoi"
- THEN the palette shows the ticket in "Tickets" and the chantier in "Chantiers", with the words that agree marked

#### Scenario: Accents

- GIVEN a ticket "Prepare the Événement"
- WHEN the user types "evenement"
- THEN the palette shows this ticket

#### Scenario: Description of a ticket

- GIVEN a ticket with the typed word only in its description
- THEN the palette shows the ticket with the part of the description that contains the word

#### Scenario: Description of a row

- GIVEN a synced ticket of Nora Lind in "Sprint 12", with the ID `TOD-31`
- WHEN the palette shows this ticket
- THEN its row shows `TOD-31` and "Nora Lind"

#### Scenario: Notes

- GIVEN a note of the user on 21 December that contains "invoice"
- WHEN the user types "invoice"
- THEN the group "Notes" shows the part of the note and its day

#### Scenario: Many results

- GIVEN 40 tickets that agree with the text
- WHEN the palette shows the results
- THEN it shows 8 tickets and the text "More tickets agree. Type more words."

#### Scenario: No result

- WHEN nothing agrees with the text
- THEN the palette shows "No results", and the action that creates a ticket

#### Scenario: Search error

- WHEN the search of the tickets and of the notes fails
- THEN the palette shows an error, and the other groups stay available

### Requirement: Order of the results

The palette SHALL show the best results first in each group.
It SHALL show the chantiers, then the sprints, before the tickets, unless the text is the Notion ID of a ticket.

#### Scenario: Chantiers and sprints

- GIVEN a chantier, a sprint, and a ticket that agree with the text
- WHEN the palette shows the results
- THEN the group "Chantiers" is first, the group "Sprints" is second, and the group "Tickets" is after them

#### Scenario: Completed tickets

- GIVEN an incomplete ticket and a completed ticket with the same title
- WHEN the palette shows the two tickets
- THEN the incomplete ticket is first

#### Scenario: Cancelled tickets

- GIVEN more than 8 tickets that agree with the text, and some of them are cancelled
- WHEN the palette shows the results
- THEN the cancelled tickets do not take the place of an incomplete ticket

#### Scenario: Name of a page

- GIVEN tickets with the word "backlog" in their title, and no chantier or sprint with this word
- WHEN the user types "backl"
- THEN the group "Pages" is first, because the name of the page starts with the text

### Requirement: Search by Notion ID

The palette SHALL find a ticket by the ID of its Notion page.

#### Scenario: Full ID

- GIVEN a ticket with a Notion page that has the ID `TOD-31`
- WHEN the user types "tod-31"
- THEN this ticket is the first result

#### Scenario: Number

- GIVEN the same ticket, and a different ticket "Update 31 accounts"
- WHEN the user types "31"
- THEN the ticket `TOD-31` is the first result, and the other ticket is after it

#### Scenario: Part of a number

- GIVEN a ticket with the ID `TOD-310`
- WHEN the user types "31"
- THEN the ID of this ticket does not agree with the text

#### Scenario: Notion page that todai did not read

- GIVEN a ticket with a link to a Notion page, and no content for this page
- WHEN the user types the ID of the page
- THEN the palette does not show the ticket, and it does not send a request to Notion

### Requirement: Open a result

The palette SHALL close and open the selected result with Enter or with a click.

#### Scenario: Ticket

- GIVEN the page of a chantier
- WHEN the user opens a ticket of a different sprint from the palette
- THEN the window of the ticket opens above the page of the chantier

#### Scenario: Close the ticket

- GIVEN a ticket that the user opened from the palette
- WHEN the user closes its window
- THEN the same page is visible, and the focus goes back to its position before the palette

#### Scenario: Other results

- WHEN the user opens a chantier, a sprint, a note, or a page
- THEN the application shows its page

#### Scenario: Person

- WHEN the user opens a person
- THEN Team View opens and highlights this person in its current tab

#### Scenario: Person who is not in the Constellation

- GIVEN the tab "Constellation" and a person who is not in the drawing
- WHEN the user opens this person
- THEN Team View opens its tab "Recap" and highlights the column of this person

#### Scenario: Unsaved change

- GIVEN a page that asks for a confirmation before the user leaves it
- WHEN the user opens a different page from the palette
- THEN the page asks for the same confirmation

#### Scenario: Fast typing

- GIVEN a search that is in progress, and no use of the arrow keys
- WHEN the user presses Enter
- THEN the palette waits for the results of the typed text, and opens the first one

### Requirement: Show a ticket in its list

The palette SHALL show the selected ticket in its list with Command and Enter, or with Command and a click.
On other systems than macOS, Control SHALL replace Command.

#### Scenario: Ticket with a sprint and a chantier

- GIVEN a ticket with a sprint, a chantier, and a day
- WHEN the user presses Command and Enter
- THEN the page of the sprint opens, shows the ticket, and highlights it for a short time

#### Scenario: Ticket without a sprint

- WHEN the ticket has a chantier and no sprint
- THEN the page of the chantier opens

#### Scenario: Ticket with only a day

- WHEN the ticket has only a day
- THEN the application opens this day in the calendar, or the page "Today" for the current day

#### Scenario: Ticket of a later month

- GIVEN a ticket with only a day, in a month after the current one
- THEN the window of the ticket opens, because the calendar does not show this month

#### Scenario: Ticket of the backlog

- WHEN the ticket is incomplete and has no sprint, no chantier, and no day
- THEN the page "Backlog" opens

#### Scenario: Ticket without a list

- WHEN the ticket is complete and has no sprint, no chantier, and no day
- THEN the window of the ticket opens

#### Scenario: Long list

- GIVEN a sprint with 1,000 tickets that shows the first 50 tickets
- WHEN the selected ticket is not in these tickets
- THEN the page shows more tickets, up to the selected ticket

#### Scenario: Ticket that a filter hides

- GIVEN a page with a filter that hides the selected ticket
- WHEN the page opens from the palette
- THEN a message tells that the filters hide the ticket, with the button "Show it"
- AND the filters change only when the user clicks this button

#### Scenario: Ticket with a hidden status

- GIVEN a page that hides the status of the selected ticket
- WHEN the page opens from the palette
- THEN a message tells that the status hides the ticket, with the button "Configure"

#### Scenario: Other results

- WHEN the selected result is not a ticket
- THEN Command and Enter operate as Enter

### Requirement: Actions

The palette SHALL have actions to create a ticket and to refresh from Notion.
It SHALL also have actions to change the workspace and to change the theme.

#### Scenario: Create a ticket

- GIVEN the text "Call the bank" in the field
- WHEN the user selects "Create the ticket “Call the bank”"
- THEN todai creates this ticket on the current day, as on the page "Today"
- AND a message tells it, with the button "Open"

#### Scenario: No accidental ticket

- GIVEN a text and one or more other results
- THEN the action that creates a ticket is the last result, and it is not selected first

#### Scenario: Error during the creation

- WHEN todai cannot create the ticket
- THEN the palette stays open with its text, and shows the error

#### Scenario: Refresh from Notion

- WHEN the user selects "Refresh from Notion"
- THEN todai reads the sprints, their synced tickets, and the chantiers again
- AND the palette closes, and a message gives the result

#### Scenario: Refresh on the page of a synced chantier

- GIVEN the page of a chantier with synced tickets
- WHEN the user selects "Refresh from Notion"
- THEN todai also reads the tickets of this chantier

#### Scenario: No connection to Notion

- WHEN the workspace has no connection to Notion, or no database of chantiers
- THEN the palette does not show "Refresh from Notion"

#### Scenario: Change the workspace

- GIVEN the workspaces "Harbor" and "Personal", with "Harbor" open
- WHEN the user types "personal" and selects the action of this workspace
- THEN todai saves the changes in progress and opens "Personal", as from the side panel

#### Scenario: Change the theme

- GIVEN the light theme
- WHEN the user types "dark" and selects "Use the dark theme"
- THEN the application uses the dark theme, and the palette does not show this action again

### Requirement: Workspace that is not available

The palette SHALL stay usable when the application cannot open the current workspace.

#### Scenario: Content

- GIVEN a workspace that todai cannot open
- WHEN the user opens the palette
- THEN it shows only the settings pages, the other workspaces, and the themes

### Requirement: Last items on this computer

The application SHALL keep the last items of each workspace on this computer only.

#### Scenario: Items to keep

- WHEN the user opens the window of a ticket, a sprint, a chantier, or a note
- THEN this item is the first one of the last items, also when the user did not use the palette

#### Scenario: Content to keep

- THEN the application keeps the type and the ID of each item, and not its title

#### Scenario: Synchronization of the team

- WHEN the user pushes changes to the team
- THEN the push does not contain the last items

#### Scenario: Application opened again

- WHEN the user closes and opens the application
- THEN the group "Recent" shows the same items

### Requirement: Keyboard and screen readers

The user SHALL be able to do all the operations of the palette with the keyboard.

#### Scenario: Arrow keys

- WHEN the user presses the arrow keys down and up
- THEN the selection goes to the next or previous result, also in a different group
- AND the focus stays in the search field

#### Scenario: Ends of the list

- GIVEN the last result selected
- WHEN the user presses the arrow key down
- THEN the palette selects the first result

#### Scenario: Selection during a search

- WHEN the results change because the user types
- THEN the palette selects the first result

#### Scenario: Input method

- GIVEN a text that the user composes with an input method
- WHEN the user presses Enter to accept the text
- THEN the palette does not open a result

#### Scenario: Screen reader

- WHEN the selection or the results change
- THEN the screen reader tells the selected result with its group, or the number of results

#### Scenario: Small window

- GIVEN a small window
- THEN the results scroll, and the search field and the keys at the bottom stay visible

#### Scenario: Reduced motion

- GIVEN a system that asks for less motion
- THEN the palette opens and closes without an animation

### Requirement: Speed of the search

The palette SHALL show the results without a visible delay.

#### Scenario: Large workspace

- GIVEN a workspace with 5,000 tickets and 1,000 notes
- WHEN the user types a letter
- THEN the command returns the results in less than 50 milliseconds

#### Scenario: Results that arrive late

- GIVEN the results of a text on the screen
- WHEN the user types more letters
- THEN the previous results stay visible until the new ones arrive
- AND the results of an older text never replace those of a newer text
