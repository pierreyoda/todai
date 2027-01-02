## ADDED Requirements

### Requirement: Actions of a ticket

The palette SHALL show the actions of the selected ticket with Command and K, or Control and K on other systems than macOS.
The palette SHALL apply the same rules as the menu of the ticket.

#### Scenario: Complete a ticket

- WHEN the user selects a ticket, shows its actions, and starts "Complete"
- THEN the ticket is completed
- AND the palette closes and a message tells it

#### Scenario: Move to tomorrow

- WHEN the user starts "Move to tomorrow"
- THEN the ticket is on the next day
- AND the message has an undo

#### Scenario: Pointer

- WHEN the user clicks the button of the row of a ticket
- THEN the palette shows the actions of this ticket

#### Scenario: Other result

- WHEN the selected result is not a ticket and the user presses Command and K
- THEN the palette does not change

#### Scenario: Go back

- WHEN the palette shows the actions of a ticket and the user presses Escape
- THEN the palette shows the previous results, with the same text and the same selected row

#### Scenario: Ticket from Notion

- WHEN the menu of a ticket from Notion does not permit a change of its sprint
- THEN the palette does not permit it, and gives the same reason

#### Scenario: Error

- WHEN an action fails
- THEN the palette stays open and shows the error

### Requirement: Completed tickets in the results

The palette SHALL hide the completed and cancelled tickets by default.
The palette SHALL let the user show them, and SHALL keep this choice on this computer.

#### Scenario: Default

- WHEN a completed ticket agrees with the text
- THEN the results do not contain it
- AND a row gives the number of the hidden tickets

#### Scenario: Show them one time

- WHEN the user opens the row of the hidden tickets
- THEN the results of this search contain them, after the other tickets
- AND the choice does not change

#### Scenario: Show them always

- WHEN the user starts "Show the completed tickets in the search" and restarts todai
- THEN the results contain the completed tickets

#### Scenario: Notion ID

- WHEN the text is the Notion ID of a completed ticket
- THEN the palette shows this ticket
