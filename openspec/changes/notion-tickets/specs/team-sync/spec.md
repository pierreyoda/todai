## ADDED Requirements

### Requirement: Merge of synced tickets

The application SHALL merge the title, the progress, and the weight of a synced ticket without a question.

#### Scenario: Different titles

- GIVEN a ticket that is synced with the same page on both sides
- WHEN the two sides have different titles
- THEN the application keeps the most recent title

#### Scenario: Regular ticket

- WHEN both sides changed the title of a regular ticket to different values
- THEN the application asks the user

#### Scenario: Pull requests of two members

- GIVEN two members who synchronize the same ticket
- WHEN each one gets the link to the same pull request from Notion
- THEN the ticket has one link to this pull request after a pull

### Requirement: One ticket for each page

The application SHALL keep only one synced ticket for each Notion page after a pull.

#### Scenario: Existing ticket and new ticket

- GIVEN a regular ticket that the user synced with a page
- WHEN the team version contains a different ticket for the same page
- THEN the application keeps the oldest ticket and deletes the other one

#### Scenario: Values of the two tickets

- WHEN only the deleted ticket has a day or a sprint
- THEN the ticket that stays gets this value

#### Scenario: Descriptions

- WHEN the two tickets have different descriptions
- THEN the ticket that stays has the two descriptions
