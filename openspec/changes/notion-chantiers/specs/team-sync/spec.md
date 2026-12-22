## ADDED Requirements

### Requirement: Merge of linked chantiers

The application SHALL merge the name of a linked chantier without a question.

#### Scenario: Different names

- GIVEN a chantier that is linked to the same page on both sides
- WHEN the two sides have different names
- THEN the application keeps the most recent name

#### Scenario: Unlinked chantier

- WHEN both sides changed the name of an unlinked chantier to different values
- THEN the application asks the user

### Requirement: One question for the database

The application SHALL merge the setup of the Notion database as one value.

#### Scenario: Two databases

- WHEN two members select different databases before they synchronize
- THEN the application asks one question and never mixes their columns

### Requirement: One chantier for each page

The application SHALL keep only one chantier for each Notion page after a pull.

#### Scenario: Link and import

- GIVEN a chantier that the user linked to a page
- WHEN the team version contains a different chantier for the same page
- THEN the application keeps the oldest chantier and moves all the tickets to it

#### Scenario: Notes

- WHEN the two chantiers have different notes
- THEN the chantier that stays has the two notes

#### Scenario: Late ticket

- GIVEN a duplicate that the application deleted
- WHEN a pull contains a ticket of this duplicate
- THEN the application moves the ticket to the chantier that stays
