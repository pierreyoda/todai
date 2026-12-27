# Design: People in Team

This change extends `team-recap`. The other rules of that change stay.

## Decisions

The user made the first two decisions. The other decisions are part of this proposal.

| Subject                 | Decision                                                    |
| ----------------------- | ----------------------------------------------------------- |
| Drawing of the team     | The Constellation, on its own tab of Team View              |
| Pages                   | Sprints and Chantiers, and the recap as before              |
| Selection               | One selection for all the pages. The order is also the same |
| Migration               | None                                                        |
| Format of `recap.json`  | No change                                                   |
| Person without GitHub   | One state only: "No GitHub account"                         |
| GitHub accounts         | Only the members of the team                                |
| Filter "Mine"           | Replaced by the row of people                               |
| Menu of the assignees   | Replaced by the row in a sprint and in a chantier only      |
| People that are pressed | Local to this computer, and never shared                    |
| Large workspaces        | The Constellation draws 8 chantiers and 12 people at most   |
| Color of a person       | Calculated from the Notion IDs of the team. Not stored      |

## Terms

| Term          | Meaning                                                                     |
| ------------- | --------------------------------------------------------------------------- |
| Team person   | A person of Notion in the selection. `team-recap` calls them "recap person" |
| Team member   | A person with a file in `members/`, known by their GitHub username          |
| GitHub link   | The association of a team person with one team member                       |
| Row of people | The line of avatars above the tickets or the chantiers                      |
| Pressed       | The state of a person whose tickets the page shows                          |
| Synced ticket | A ticket with a `notionPageId`, as in `notion-tickets`                      |

## Who has a ticket

All the pages use the same rule. It is the rule of the columns of Team Recap:

1. A synced ticket is of its people in Notion.
2. A ticket with an assignee in todai is also of the team person with this GitHub link.
3. In a workspace without a team, a regular ticket is of the user.
4. If no team person has the ticket, it is in one of three groups:

| Group           | Contents                                                                      |
| --------------- | ----------------------------------------------------------------------------- |
| "Others"        | The tickets of people who are not in the selection                            |
| "Nobody"        | The tickets without a person in Notion and without an assignee                |
| "Not known yet" | The synced tickets that this workspace did not read, for example after a pull |

A ticket with two team persons is of the two persons. A total counts it one time.

todai already sends the Notion IDs of the people to the pages, with the page of each ticket.
Thus, the pages need no new data for the tickets.

## Section in the settings

The section is on the page "Settings › Team", at the same place as today. It has two parts.

1. **The list of the team persons**, in their order. Each row has these items:
   - the handle to move the row, the avatar, the name, and the mark "You";
   - the number of tickets in the sprint, and the number of chantiers;
   - the GitHub link, and the button to remove the person.
2. **"Also in your Notion tickets"**: the other people of the tickets. A click adds a person at the end.

The second part shows 8 people at most: first the team members, then the people with the most tickets.
The search field finds all the others. It ignores accents and uppercase, as today.

Each change applies immediately. The row moves to its new place with an animation.
The keyboard can also move a row: Alt with an arrow key.

The sprint is the one that Team View opens on. Without a sprint, the rows show only the chantiers.
The button "See the team" opens Team View.

### GitHub link

| State              | Row                                                                |
| ------------------ | ------------------------------------------------------------------ |
| User               | Their username. There is no menu, because todai knows who they are |
| With a GitHub link | The username. A click opens the menu                               |
| Suggestion         | "Link zoe-martin?", and a second button that opens the menu        |
| Without a link     | "No GitHub account". A click opens the menu                        |
| No team            | Nothing. The section does not speak about GitHub                   |

- When the user adds a person, todai makes the link if the names agree, as today.
- A suggestion is for a person who is already in the list. For example, their member joined the team later.
- The names must agree, and nobody else can have the same name. The member must have no other link.
- The menu shows the members without a link, the current member, and "No GitHub account".
- If the user selects "No GitHub account", the suggestion goes away on this computer.
  `recap.json` has no place for this choice. Thus, a teammate can still see the suggestion.

## Team View

The page "Team Recap" gets the name "Team View". Its address does not change. It has two tabs:

- **Recap**: the page as before.
- **Constellation**: the drawing, on all the space below the title.

The tabs are on the line of the title, to give more height to the content. The subtitle goes away.
This computer keeps the last tab. The menu of the sprints applies to the two tabs.
Without a sprint, the drawing shows only the tickets of the chantiers.

## Constellation

The Constellation is a drawing with the team persons around their chantiers.
It goes up to the sides of the page. The persons, the labels, and the lines are larger in a larger window:
up to two times their usual size. With more than 8 persons, they can be 20% smaller in a small window.
The text grows less than the drawing: from 11 to 16 pixels.

| Item              | Drawing                                                                 |
| ----------------- | ----------------------------------------------------------------------- |
| Person            | An avatar. It is larger with more tickets, between two limits           |
| GitHub link       | A full ring with the GitHub mark. Without a link, the ring has dashes   |
| Chantier          | A label with a ring. The ring has the same parts as the donut           |
| Tickets           | A line from the person to the chantier. It is thicker with more tickets |
| Completed tickets | Lights that move along the line to the chantier, 5 at most on each line |

A switch selects the tickets: the sprint, or "Chantiers" for all the tickets of the chantiers.

### Large workspaces

A large workspace has about 1,000 tickets, 30 people, and 80 chantiers. Most chantiers are dismissed: about 70.
Its largest sprint has tickets of about 70 chantiers. A drawing of all these chantiers is not readable. Thus:

- The drawing has the 8 chantiers with the most tickets of the team persons.
- The label "Other chantiers" contains the remaining ones, and all the dismissed ones.
- The drawing has the first 12 team persons of the list. Its text tells how many are not in the drawing.
- The drawing does not contain the tickets without a chantier. Its text tells their number.

### Interaction

- When the pointer is on a person, only their lines and their chantiers stay bright. A chantier operates in the same way.
- A click on a chantier opens its page. The label "Other chantiers" has no page.
- A click on a person or on "Other chantiers" keeps this highlight. A second click, a click on the background, or Escape removes it.
- The text below the drawing gives the name and the numbers.
- The Tab key goes from one item to the next one. Enter operates as a click. Space does also, but not on a chantier.

### Motion

- New persons appear with a short animation. The other persons move to their new places.
- The items move slowly, by 5 pixels at most.
- The drawing stops when it is not visible, or when the window is hidden.
- If the system asks for reduced motion, nothing moves, and the lights stay at a fixed place on the line.

## Row of people

The row is below the header of a sprint and of a chantier. It is the same for the list and for the board.
The page of the chantiers has it too, above the sections.

- Each person has an avatar, a ring with their progress, their first name, and "2 / 5" completed tickets.
- If two team persons have the same first name, the row shows their full names.
- The order is the order of the selection. "Others", "Nobody", and "Not known yet" come last.
- The row shows only the persons and the groups with a ticket on the page, and those that are pressed.
- If the user is not in the selection, the row shows them first, and "Others" does not count their tickets.
  Thus, no user loses the filter "Mine".
- Without a team person, the button "Choose people" is at the end of the row. It opens the settings.
- If the page has no synced ticket and no assignee, there is no row. But if a person is pressed, the row stays.
- In a narrow window, the row scrolls horizontally.

### Pressed persons

- A click presses a person, and a second click releases them. More than one person can be pressed.
- The page shows the tickets of all the pressed persons.
- The header shows the names of the pressed persons, with a button to clear them.
- The pressed persons stay the same in all the sprints and chantiers. This computer keeps them for each workspace.
- If "Mine" was selected before this change, the user starts as pressed.
- When a person is pressed, the user cannot drag the tickets to change their order, as with the other filters.

### Progress

- The bar of a sprint and the donut of a chantier keep the size of their parts.
- In each part, the portion of the pressed persons stays bright. The remaining portion fades.
- A line below the bar tells the numbers, for example "Tobias: 33% completed, 1 of 3 tickets".
- A ticket without a weight counts as the median of the whole group, as in `ticket-weights`.
- When the pointer is on a ticket, its light is in the bright portion of the donut.

### Speed

These are the times of a sprint with 1,000 tickets and 30 people, in the production build with WebKit. For each time, the table gives the slower one of the list and the board:

| Action             | Median | Slowest of 12 |
| ------------------ | ------ | ------------- |
| Press a person     | 127 ms | 135 ms        |
| Press a second one | 142 ms | 166 ms        |
| Show everyone      | 177 ms | 185 ms        |

- When the pressed persons change, a list draws its first 12 tickets immediately.
- Then it draws 12 more tickets at a time, up to its usual 50.
- Without this, "Show everyone" took 368 ms, and up to 764 ms.

### List of the chantiers

- Each chantier shows the avatars of its team persons: 4 at most, then the number of the others.
- When a person is pressed, the chantiers without a ticket of this person fade. They stay usable.
- The avatars of the other persons become gray. Their initials stay readable.
- The other chantiers show the number of tickets of this person, for example "3 of 6 tickets".
- The row counts only the chantiers of the page. The dismissed chantiers do not count.

## Colors

- A team has 10 colors. Each color is easy to see apart from the others and from the accent color, in the two themes.
- In the light theme, two colors look like other colors. todai uses them only for a team of more than 8 persons.
- Each person of the team has a different color, up to 10 persons. After that, todai uses each color an equal number of times.
- Each Notion ID gives an order of preference for the colors. The person with the strongest preference for a color gets it.
- The result depends only on the persons in the team. The order and the page do not change it.
- When a person joins or leaves the team, a small number of the other colors can change.
- A person who is not in the team is gray.
- The user always has the accent color, and the ring of the current avatars.
- The avatar of an assignee in a ticket has the color of the team person with this GitHub link.
- In a team of more than 10 persons, two persons can have the same color. The initials and the name always identify a person.

## Team folder

`recap.json` does not change. Its people are the team persons, and `githubLogin` is the GitHub link:

```json
{
  "people": [
    {
      "id": "8f0c1f8e-2a53-4a5e-9a0e-6f1f5a0f7d11",
      "name": "Zoe Martin",
      "githubLogin": "zoe-martin"
    }
  ],
  "createdAt": "2026-12-25T10:00:00Z",
  "updatedAt": "2026-12-25T10:00:00Z",
  "updatedBy": "octocat"
}
```

- The name of the file stays, because a new name would hide the selection from the older versions.
- The merge stays the same: person by person, without a question.
- The preview of a push and the text of a pull request use the name "People in Team".

## New command

`list_people_tickets` reads the tickets of the sprints and of the chantiers. It puts the same ones together:

| Value                      | Meaning                                                |
| -------------------------- | ------------------------------------------------------ |
| `people`                   | The Notion IDs of the people, or `null` if not known   |
| `assignee`                 | The GitHub username in todai, if there is one          |
| `isSynced`                 | Whether the tickets are synced with Notion             |
| `chantierId`, `isInSprint` | The chantier, and whether the asked sprint contains it |
| `state`, `weight`          | The progress and the points, as for the sprints        |
| `count`                    | The number of tickets                                  |

The pages apply the rule "Who has a ticket" to these values. Thus, only one place contains this rule.
On a workspace with 1,000 tickets, the command takes 8 ms.

## Messages

| Case                        | Text                                                                         |
| --------------------------- | ---------------------------------------------------------------------------- |
| Hint of the section         | Everyone you work with, from the tickets in Notion. GitHub is optional       |
| Constellation, no highlight | 6 people on 5 chantiers · 14 tickets in Sprint 24                            |
| People not in the drawing   | 3 more people aren't shown                                                   |
| Number of links             | 4 of 6 linked to GitHub · 1 to confirm                                       |
| Before the push             | The next push shares these people, and their GitHub accounts, with your team |
| Pressed person, no ticket   | Tobias has no ticket here                                                    |
| No person to add            | Everyone who has tickets in Notion is here                                   |

## Implementation

| Module                                  | Contents                                                            |
| --------------------------------------- | ------------------------------------------------------------------- |
| `src-tauri/src/commands/recap.rs`       | The new command. The other commands stay                            |
| `src-tauri/src/team/summary.rs`         | The new name in the preview                                         |
| `src/lib/domains/people/`               | The new domain: the selection, the rule, the row, the Constellation |
| `src/lib/domains/recap/`                | The page only. It uses the domain `people`                          |
| `src/lib/domains/tickets/`              | The filter of the list and of the board                             |
| `src/lib/domains/planning/`             | The bright portion of the bar and of the donut, and the avatars     |
| `src/lib/shell/PlanningPage.svelte`     | The row below the header                                            |
| `src/routes/settings/team/+page.svelte` | The section                                                         |

- The domain `people` uses `team` and `workspaces` only. The section gets the sprint and the chantiers from its route.
  Thus, `planning`, `tickets`, and `recap` can use `people` without a cycle.
- The names `recap_people` and `recap.json` stay in the code of the storage. A comment explains why.
- Pure functions calculate who has a ticket, the places of the drawing, and the portions. The tests use them without a screen.
- The lines of the Constellation are an SVG drawing. The persons and the chantiers are buttons of the page.
  Thus, the keyboard and a screen reader can use them. The Constellation needs no new library.

## Alternatives

- **The Regatta.** Each chantier is a boat that moves to "Done". It shows less about who works on what.
- **The Orbits.** The persons turn around the progress of the team. This drawing gives the least information.
- **A new table and a new file for the people.** They would contain the same values as the current ones.
- **Two states: "Not on GitHub" and "Not selected yet".** They need a migration and a new format of the file.
- **All the chantiers in the drawing.** Not readable with 71 chantiers.
- **The row together with "Mine" and the menu of the assignees.** This makes three filters for one question.

## Assumptions to confirm

- The rule of Team Recap for a person of a ticket is also correct for the sprints and the chantiers.
- The user accepts that "Mine" does not show the regular tickets without an assignee anymore, in a team.
  These tickets are in the group "Nobody".
- A person in the selection always gets a column in Team Recap.
- The Constellation moves at 30 images per second. In WebKit, its largest drawing (12 persons and 9 labels)
  uses 11% of one core of the processor in the usual window, and 17% on a screen of 1920 × 1080 pixels.
  It uses less than 1% when it is not visible, or with reduced motion.
