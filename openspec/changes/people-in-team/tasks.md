# Tasks

Before step 1, the user approves this change. Each step keeps the application usable.

## 1. Common base

- [x] 1.1 Create the domain `people`. Move the selection and the rule "Who has a ticket" from the domain `recap`.
- [x] 1.2 Apply the rule to a ticket of the lists, with the Notion IDs of its page.
- [x] 1.3 Add the command `list_people_tickets`, with tests and a measurement on 1,000 tickets.
- [x] 1.4 Calculate the color of a person from their Notion ID.
- [x] 1.5 Make sure that Team Recap shows the same columns as before.

## 2. Section "People in Team"

- [x] 2.1 Replace the current section with the list of the team persons and the people to add.
- [x] 2.2 Show the GitHub link, its menu, and its suggestion.
- [x] 2.3 Animate a new, a moved, and a removed row. Keep the order with the keyboard.
- [x] 2.4 Use the new name in the section, in the preview of a push, and in a pull request.

## 3. Constellation

- [x] 3.1 Calculate the persons, the chantiers, and the lines to draw, with their limits.
- [x] 3.2 Draw them, with the switch between the sprint and the chantiers.
- [x] 3.3 Highlight a person or a chantier with the pointer, a click, and the keyboard.
- [x] 3.4 Stop the motion when the drawing is not visible, and with reduced motion.
- [x] 3.5 Measure the load of the processor in WebKit with 12 persons and 9 labels.

## 4. Sprints and Chantiers

- [x] 4.1 Add the row of people to a sprint and to a chantier, for the list and for the board.
- [x] 4.2 Filter the tickets, and keep the pressed persons on this computer. Read the old value "Mine".
- [x] 4.3 Highlight the portion of the pressed persons in the bar and in the donut.
- [x] 4.4 Add the row and the avatars to the list of the chantiers.
- [x] 4.5 Remove "Everyone" and "Mine", and the menu of the assignees of these pages.
- [x] 4.6 Remove the command `list_my_tickets` if nothing uses it.

## 5. Checks

- [x] 5.1 Test the pages in light mode and in dark mode, with the keyboard, and with the accessibility checks.
- [x] 5.2 Test an empty selection, a workspace without a team, and a workspace without Notion.
- [x] 5.3 Measure a sprint with 1,000 tickets and 35 people.
- [x] 5.4 Test a pull and a push with a version without this change.

## 6. Team View

- [x] 6.1 Rename "Team Recap" to "Team View" in the side panel, on the page, and in the README.
- [x] 6.2 Add the tabs "Recap" and "Constellation", and keep the last one on this computer.
- [x] 6.3 Move the Constellation from the settings to its tab, on all the space of the page.
- [x] 6.4 Test the drawing in small and large windows, with 12 persons, in the two themes, and with the keyboard.

## 7. End

- [ ] 7.1 Let the user try the feature in the real application, with their workspace.
- [ ] 7.2 Merge the specifications into `openspec/specs/` and archive this change after the release.
