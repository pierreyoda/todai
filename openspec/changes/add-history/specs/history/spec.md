# History

## ADDED Requirements

### Requirement: Record of each change

The application SHALL record each change of the tickets, the tags, the links, the sprints, the chantiers, the people of the recap, and the notes.
Each entry SHALL contain the date, the author, the action, and the values before and after.

#### Scenario: Change of a title

- WHEN the user changes the title of a ticket
- THEN the history contains one entry with the previous title and the new title

#### Scenario: Action on many objects

- WHEN the user moves 5 tickets with one action
- THEN the history contains one entry for the 5 tickets

#### Scenario: Failed action

- WHEN an action fails
- THEN the data does not change and the history contains no entry

#### Scenario: Automatic refresh of a link

- WHEN the application refreshes the state of a GitHub link
- THEN the history contains no entry

#### Scenario: New command without the history

- WHEN a developer adds a command that writes without the common function
- THEN the write fails, and the test of the command fails

#### Scenario: Refresh from Notion

- WHEN a refresh from Notion changes 12 tickets
- THEN each of the 12 tickets has a new ground with the value of Notion
- AND the history shows one row with the author "Notion"

#### Scenario: Save without a difference

- WHEN the user saves a ticket with the same tags
- THEN the history contains no entry

### Requirement: Ground and edits

The application SHALL keep, for each object, a ground and the edits after it. The ground is the value after the last synchronization, or after many edits.
The current value SHALL be the ground with its edits. The application SHALL NOT change a ground or an edit after its creation.

#### Scenario: Edit

- WHEN the user changes the title of a ticket
- THEN the ground of the ticket does not change
- AND the ticket has one more edit, and the lists show the new title immediately

#### Scenario: Synchronization with local edits

- WHEN the user changed the title of a ticket, and a pull gives a new estimate for this ticket
- THEN the ticket has a new ground with the new estimate
- AND the change of the title stays on top of it, for the next push

#### Scenario: New ground

- WHEN a ticket has 3 edits and a push publishes them
- THEN the ticket has a new ground that contains the 3 edits
- AND the previous ground and the 3 edits stay in the history

#### Scenario: Edit during a push

- WHEN the user changes a ticket while a push is in progress
- THEN the new ground does not contain this change
- AND the change stays on top of the new ground

#### Scenario: Many edits before a push

- WHEN an object gets its 500th edit after its ground
- THEN the application adds a ground of type `volume`
- AND the period stays open, and the next push contains all the edits

#### Scenario: Value that the team has

- WHEN a ticket has a `sync_in` ground, and then a `sync_out` or a `volume` ground
- THEN the application uses only the `sync_in` ground to tell what the team has

#### Scenario: Private note

- WHEN a push closes a period that contains a change of a private note
- THEN the note has a new ground of type `local`, and not of type `sync_out`

#### Scenario: Pull request that is merged

- WHEN a push made a `sync_out` ground, and a teammate merges its pull request
- THEN the next pull adds a `sync_in` ground that contains the same edits

#### Scenario: Pull while the pull request is open

- WHEN a pull changes a ticket, and the edits of the user wait in an open pull request
- THEN the ticket has the changes of the team and the edits of the user

#### Scenario: New workspace

- WHEN the user creates a workspace and adds a ticket
- THEN the ticket has no ground, and one edit contains its complete value

#### Scenario: Workspace from an older version

- WHEN the user opens a workspace that already has data, for the first time with the history
- THEN the version of the team becomes the first `sync_in` ground of each object
- AND the changes that the team does not have are edits, and the current data does not change

#### Scenario: Synchronization after a ground of volume

- WHEN a ticket has a ground of volume with edits that are not published, and a pull changes this ticket
- THEN the ticket has the changes of the team and all the edits of the user

#### Scenario: Current values

- WHEN the application builds the current values from the grounds and the edits
- THEN they are equal to the values that the lists show

### Requirement: Periods

A push that publishes the changes SHALL make the new grounds and close the open period. In a local workspace, the first change of a new day SHALL do it.
The application SHALL change the data immediately, and not when the period closes.

#### Scenario: Push

- WHEN the user pushes the changes and the push succeeds
- THEN the period closes and shows the link to the pull request
- AND the next change is in a new period

#### Scenario: Push that fails

- WHEN a push fails, stops at a conflict, or has nothing to publish
- THEN the period stays open and there is no new ground

#### Scenario: Publication of a new team

- WHEN the application publishes a new team that contains only the user
- THEN the period stays open

#### Scenario: Second push to the same pull request

- WHEN the user pushes again while the pull request is open
- THEN the two periods show the link to the same pull request

#### Scenario: Discarded changes

- WHEN the user discards the changes of a closed pull request
- THEN each object has a new ground with the value of the team
- AND the discarded values stay in the history

#### Scenario: Local workspace

- WHEN the workspace is local and the user makes the first change of a new day
- THEN the period of the previous day is closed

#### Scenario: Undo before the push

- WHEN the user changes a title, cancels this change, and opens the push
- THEN the push does not contain this ticket

#### Scenario: Undo after the push

- WHEN the user cancels a change of a closed period
- THEN the ticket has its previous value, and the next push contains it
- AND a message says if the team already has the first change, or if it is in an open pull request

#### Scenario: Pull

- WHEN a pull changes 5 tickets
- THEN the history shows one row with the author "Team"
- AND the details give the login of the teammate for each ticket

#### Scenario: Data of the team

- WHEN the user pushes the changes
- THEN the team files do not contain the history

### Requirement: Undo of an action

The application SHALL let the user cancel each recorded action, or give the reason why it is not possible.
An undo SHALL change only the values that the action changed.

#### Scenario: Undo of a deletion

- WHEN the user cancels the deletion of a ticket
- THEN the ticket comes back at the same position, with its tags, its links, and its description

#### Scenario: Undo of a creation

- WHEN the user creates a ticket, pushes it, and cancels the creation
- THEN the ticket is deleted, and the next push deletes it for the team

#### Scenario: End of a synchronization

- WHEN an action stopped the synchronization of a chantier with Notion
- THEN the history shows the action without an undo, and gives the reason

#### Scenario: Restore a tag

- WHEN the user cancels the deletion of a tag
- THEN the tag comes back on all its tickets

#### Scenario: Restore an empty note

- WHEN the user deletes all the text of a note and cancels this change
- THEN the note has its previous text

#### Scenario: Later change of another value

- WHEN the user changes the title of a ticket, completes it, and cancels the change of the title
- THEN the ticket has its previous title
- AND it stays completed

#### Scenario: Undo of an undo

- WHEN the user cancels an undo
- THEN the object has the values that it had before the first undo

#### Scenario: Value from Notion

- WHEN an action changed a value that comes from Notion
- THEN the history shows the action without an undo, and gives the reason

### Requirement: Conflict

The application SHALL not replace a more recent value without a decision of the user.

#### Scenario: Value changed again

- WHEN the user cancels an old change of a title, and the title changed again after it
- THEN the application changes nothing
- AND it shows the current title and the old title, with the two choices

#### Scenario: Restore the old value

- WHEN the user selects the old value in a conflict
- THEN the object gets this value
- AND the history contains a new entry

#### Scenario: Partial conflict

- WHEN the user cancels an action on 5 tickets and one of them has a conflict
- THEN the application cancels the change of the 4 other tickets
- AND it shows the conflict of the last one

### Requirement: Undo with the keyboard

The application SHALL cancel the last action of the user with `Cmd+Z` on macOS and `Ctrl+Z` on the other systems.
The application SHALL do the canceled action again with `Shift+Cmd+Z` or `Ctrl+Shift+Z`.

#### Scenario: Undo and redo

- WHEN the user completes a ticket, presses the undo shortcut, and then presses the redo shortcut
- THEN the ticket is completed
- AND a message described each step

#### Scenario: Text field

- WHEN the focus is in a text field and the user presses the undo shortcut
- THEN only the text of the field changes

#### Scenario: Change of an assistant

- WHEN an assistant changed a ticket after the last action of the user, and the user presses the undo shortcut
- THEN the application cancels the last action of the user
- AND the change of the assistant stays

#### Scenario: Change of a teammate

- WHEN a pull changed the data after the last action of the user, and the user presses the undo shortcut
- THEN the application changes nothing
- AND the history page still permits the undo of the action

#### Scenario: Nothing to cancel

- WHEN the user did no action since the start of the application and presses the undo shortcut
- THEN the application changes nothing

### Requirement: History page

The application SHALL have a page that shows the actions of the active workspace, the most recent first.

#### Scenario: Read an action

- WHEN the user opens the history page
- THEN each row shows the time, the author, and a sentence that describes the action

#### Scenario: Filter

- WHEN the user selects an author, a type of object, or a period
- THEN the page shows only the matching actions

#### Scenario: Deleted objects

- WHEN the user selects the filter "Deleted"
- THEN the page shows the deleted tickets, tags, links, sprints, chantiers, and notes, with an action that restores them

#### Scenario: Long history

- WHEN the history contains 100,000 entries
- THEN the page shows the first 50 entries and loads the others when the user needs them

#### Scenario: Keyboard only

- WHEN the user has no mouse
- THEN the user can filter the history, read the details, and cancel an action

### Requirement: Versions of a text

The application SHALL show the versions of a note and of a description, compare them, and restore one.

#### Scenario: Compare

- WHEN the user selects two versions of a note
- THEN the application shows the added lines and the removed lines
- AND the difference does not use color alone

#### Scenario: Restore a version

- WHEN the user restores a version of a note
- THEN the note has the text of this version
- AND the text before the restoration is also a version

#### Scenario: Automatic saves

- WHEN the user writes in a note during 4 minutes without a long pause
- THEN the history shows one version for these 4 minutes

#### Scenario: Two authors

- WHEN an assistant adds a text to a note between two saves of the user
- THEN the history contains a separate version for each author

### Requirement: Duration and size

The application SHALL keep all the versions of the texts for 90 days by default, and then the version of the last ground of each period.
The application SHALL let the user change this duration and see the size of the history.

#### Scenario: Old versions

- WHEN a note has 10 versions of the same period, older than 90 days
- THEN the application keeps only the version of the ground of this period

#### Scenario: Old action

- WHEN an action on an estimate is older than 90 days
- THEN the action stays in the history and the user can cancel it

#### Scenario: Version that does not exist now

- WHEN an entry has no version now
- THEN the entry stays visible
- AND the page explains why the user cannot cancel it

### Requirement: Restoration of a backup

The application SHALL replace the history with the one of the backup when the user restores a backup.

#### Scenario: Confirmation

- WHEN the application asks for the confirmation of a restoration
- THEN it says that the more recent history will not be in the workspace
- AND it says that the backup from before the restoration contains it

#### Scenario: Backup from an older version

- WHEN the user restores a backup from an older version of the application
- THEN the restoration succeeds, and the history records the next change

### Requirement: Deletion of the history

The application SHALL let the user delete the history of the workspace, of one ticket, or of one note.

#### Scenario: Delete the complete history

- WHEN the user deletes the history and confirms
- THEN the file of the database does not contain the old texts now
- AND the current data does not change
- AND the next push contains the changes that were not published

#### Scenario: History of one ticket

- WHEN an action moved 5 tickets and the user deletes the history of one of them
- THEN the history of the 4 other tickets stays

#### Scenario: Information about the backups

- WHEN the application asks for the confirmation
- THEN it says that the current backups still contain the history

#### Scenario: Export

- WHEN the user exports a workspace without a change of the options
- THEN the file contains no history
