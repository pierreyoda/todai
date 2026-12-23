## ADDED Requirements

### Requirement: People of Team Recap in the team folder

The application SHALL store the selection of the people in `recap.json`.

#### Scenario: Selection by a member

- GIVEN a member who selected people and pushed
- WHEN a teammate pulls
- THEN the teammate has the same people, in the same order

#### Scenario: No selection

- WHEN no member selected a person
- THEN the team folder has no `recap.json` file

#### Scenario: Empty selection

- GIVEN a team folder with `recap.json`
- WHEN a member removes all the people and pushes
- THEN the file stays, with an empty list

#### Scenario: Notice before the push

- GIVEN a workspace that is linked to a team
- AND a selection with changes to push
- WHEN the user opens the section "People in Team Recap"
- THEN the section tells that the next push shares the names

#### Scenario: Data of a person

- WHEN the application writes a person in `recap.json`
- THEN the file has only their Notion ID, their name, and their GitHub username

#### Scenario: New name in Notion

- WHEN a check reads a new name for a recap person
- THEN the number of changes to push does not change

#### Scenario: Incorrect list

- WHEN `recap.json` has the same person two times
- THEN the application treats the file as incorrect

#### Scenario: Older version of todai

- WHEN a teammate uses a version of todai without Team Recap
- THEN this version pulls and pushes the other files, and does not change `recap.json`

## MODIFIED Requirements

### Requirement: Local values of synced tickets

The application SHALL keep the status and the people from Notion local.

#### Scenario: New status with the same progress

- WHEN a check changes only the status or the people of a ticket
- THEN the number of changes to push does not change

#### Scenario: People of a ticket

- GIVEN a ticket of a recap person
- WHEN the user pushes
- THEN the team folder does not tell that this person has the ticket
