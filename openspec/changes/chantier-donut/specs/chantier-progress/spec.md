## ADDED Requirements

### Requirement: Donut chart of a chantier

The application SHALL show the progress of a chantier as a donut chart on its page, beside its title.
The application SHALL count each ticket in one part of the donut only.

#### Scenario: Parts of the donut

- GIVEN a chantier has completed tickets, almost done tickets, tickets in progress, and tickets to do
- WHEN the user opens the page of the chantier
- THEN the donut shows these four parts in this order, in the color of the chantier
- AND the tickets in progress have stripes, and the tickets to do have a neutral color

#### Scenario: Numbers

- WHEN the user opens the page of a chantier
- THEN the page shows the number of tickets of each part, and the total, without an action of the user

#### Scenario: Percentage

- GIVEN 1138 of the 1139 tickets of a chantier are complete
- WHEN the user opens its page
- THEN the center of the donut shows 99%

#### Scenario: Small part

- GIVEN 1 ticket of more than 1000 is in progress
- WHEN the user opens the page of the chantier
- THEN the part of this ticket is large enough to see and to point at

#### Scenario: All tickets complete

- WHEN all the tickets of a chantier are complete
- THEN the donut is a full ring without a gap, and its center shows 100%

#### Scenario: No tickets

- WHEN a chantier has no tickets
- THEN the page shows an empty ring and the text "No tickets"

#### Scenario: Narrow window

- WHEN the window is narrow
- THEN the donut is smaller, and the title and the buttons stay usable

#### Scenario: Other pages

- WHEN the user opens the list of the chantiers, a sprint, or Team Recap
- THEN the page shows the progress bars as before

### Requirement: Interaction with the donut

The application SHALL highlight a part of the donut together with its number.

#### Scenario: Pointer on a part

- WHEN the user points at a part of the donut
- THEN this part and its number are highlighted, and the other parts fade
- AND the center shows the number and the name of this part

#### Scenario: Pointer on a number

- WHEN the user points at the number of a part
- THEN the application highlights this part in the same way

#### Scenario: Keyboard

- WHEN the user moves the keyboard focus to the number of a part
- THEN the application highlights this part in the same way

#### Scenario: End of the highlight

- WHEN the pointer or the focus leaves the part and its number
- THEN the center shows the percentage of the completed tickets again

#### Scenario: Screen reader

- WHEN a screen reader reads the header of a chantier
- THEN it gives the name and the number of each part, and it does not read the shapes

### Requirement: Animation of the donut

The application SHALL animate the donut when it appears and when its numbers change.

#### Scenario: Completed ticket

- WHEN the user completes a ticket on the page of a chantier
- THEN the parts move smoothly to their new sizes

#### Scenario: Fast changes

- WHEN a number changes during an animation
- THEN the parts continue from their visible sizes, without a jump

#### Scenario: Reduced motion

- GIVEN the system asks for reduced motion
- WHEN the donut appears or a number changes
- THEN the donut shows the result immediately
