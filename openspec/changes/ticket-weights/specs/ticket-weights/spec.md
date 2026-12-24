## ADDED Requirements

### Requirement: Progress by weight

The application SHALL show each progress in proportion to the weights of the tickets, in points.

#### Scenario: Different weights

- GIVEN a sprint has a completed ticket of 1 point and a ticket to do of 3 points
- WHEN the user opens its page
- THEN the bar is filled to 25%, and the text shows 25%

#### Scenario: Donut

- GIVEN a chantier has a ticket of 13 points in progress and a ticket of 2 points to do
- WHEN the user opens its page
- THEN the part in progress is larger than the part to do
- AND the numbers next to the donut show 1 ticket for each part

#### Scenario: Last ticket

- GIVEN only one ticket of a sprint is not completed, and its weight is very small
- WHEN the user opens the page of the sprint
- THEN the percentage is less than 100

#### Scenario: Pointed ticket

- WHEN the user points at a ticket on the page of a chantier or in Team Recap
- THEN the light has a size in proportion to the weight of this ticket
- AND the light of a small ticket is large enough to see

#### Scenario: Changed weight

- WHEN the weight of a ticket changes
- THEN the bars, the donut, and the percentages change

### Requirement: Tickets without a weight

The application SHALL count a ticket without a weight as the median of the weights in its group.
The group SHALL be the sprint, or the chantier on its page and in the list of the chantiers.

#### Scenario: Some weights

- GIVEN the weights of a chantier are 2, 5, and 13, and a fourth ticket has no weight
- WHEN the user opens the page of the chantier
- THEN the fourth ticket counts as 5 points
- AND the page tells "1 ticket without a weight counts as 5 points"

#### Scenario: No weights

- GIVEN no ticket of a chantier has a weight
- WHEN the user opens the page of the chantier
- THEN all the tickets count the same, and the page does not tell about weights

#### Scenario: Estimate in minutes

- GIVEN a ticket has an estimate in minutes
- WHEN a page shows the progress of its sprint
- THEN the ticket counts as a ticket without a weight

#### Scenario: Tickets of some people

- WHEN the user shows only their tickets in a sprint, or opens Team Recap
- THEN the tickets without a weight count as the median of the whole sprint
