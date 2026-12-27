# todai

A day-by-day tasks-management and notes-taking application: personal, or shared with a team through a private GitHub
repository.

## Development

To start the development build, use this command:

```bash
pnpm tauri:dev
```

This command uses `src-tauri/tauri.dev.conf.json`, which gives the development build its own identifier.
Thus, the development build has its own workspace list, backups, and logs. The installed application keeps its data.

Do not use `pnpm tauri dev` alone. It opens the data of the installed application, and can migrate it.
Do not import a workspace of the installed application into the development build. Import a copy of its file.

### Checks

Run these commands before you open a pull request. The CI runs the same checks.

```bash
pnpm lint                              # format and lint, with Biome
pnpm check                             # types of the Svelte and TypeScript files
pnpm test                              # unit tests, with the architecture and design system tests
pnpm build                             # production build
pnpm test:a11y                         # browser tests in WebKit: run `pnpm exec playwright install webkit` once
cd src-tauri && cargo test --locked    # backend tests
```

Set `A11Y_PORT` to change the port of the browser tests. Their default is `1433`.

The browser tests have two suites: the shared components, and the application. Add `--project=design-system` or
`--project=app` to run one of them. On a pull request, the CI runs only the tests that the changed files concern.
Run `pnpm test:a11y:changed` to do the same for the changes since `origin/main`.

The architecture and its rules are in [ARCHITECTURE.md](ARCHITECTURE.md). The visual rules are in
[STYLE_GUIDE.md](STYLE_GUIDE.md). The guide for contributors and agents is [AGENTS.md](AGENTS.md). Its section
[Keep the documents correct](AGENTS.md#keep-the-documents-correct) applies to each change.

### Editor

Git ignores the settings of the editors, thus each person keeps their own. For VS Code, we recommend these extensions:

| Extension                 | Use                                             |
| ------------------------- | ----------------------------------------------- |
| `svelte.svelte-vscode`    | Svelte                                          |
| `tauri-apps.tauri-vscode` | Tauri                                           |
| `rust-lang.rust-analyzer` | Rust                                            |
| `biomejs.biome`           | Format and lint, with the rules of `biome.json` |

Also add `"svelte.enable-ts-plugin": true` to your settings. The TypeScript files then know the types of the Svelte components.

## Design

[STYLE_GUIDE.md](STYLE_GUIDE.md) gives the visual rules, and
[the component catalog](src/lib/shared/ui/README.md) the shared components.

## Command palette

**⌘P**, or **Search** in the side panel, finds the tickets, the chantiers, the sprints, the notes, the people and the
pages of the workspace, from any page. Before you type, it shows what you opened last.

- <kbd>↑</kbd> and <kbd>↓</kbd> pick a result, <kbd>Enter</kbd> opens it: a ticket opens above the current page.
  <kbd>⌘Enter</kbd> shows the ticket in its list instead.
- The Notion ID of a ticket finds it.
- It also does a few things: create a ticket for today from the text, refresh from Notion, open another workspace, change
  the theme.

## Charts

**Charts**, next to **List** and **Board** on the page of a sprint or of a chantier, shows all its tickets, whatever the
filters:

- **Progress**: the completed points, by day for a sprint and by week for a chantier, with the scope. A sprint has an even
  pace to compare with. A chantier has its due day, and the days between which it's likely completed, once 10 tickets and
  4 weeks can tell.
- **Days in the current status**: a dot for each ticket in progress. A click opens it.
- **Usual time in each status**, for the completed tickets with dates.
- **Points by chantier**, for a sprint.

The dates come from the date columns of the tickets in Notion: `Date PROD` for the status `PROD`, for example. Change
the column of each status in **Settings › Integrations**. A sprint or a chantier gets the dates of its tickets at its next
refresh. todai records the changes of a scope since December 2026: what was before is an estimate, as a dotted line.

## Teams

A workspace can be shared with a team: its tickets, sprints, chantiers and tags, as JSON files in a folder of a private
GitHub repository. There is no server. Everyone keeps working on their own copy, and synchronizes it with **Pull** and
**Push**. Notes stay private, except those you share one by one.

### Preparing the repository

1. Create a **private** repository on github.com with a first commit, e.g. its README. todai refuses a public one. Prefer
   a repository only for this: in one with code, each push can start its GitHub Actions, and everyone who can read the
   code can read the tickets.
2. Give each member **write** access to it: todai pushes to a branch of the repository, never to a fork.
3. Allow at least one way to merge pull requests. todai squashes if it can.
4. Check that members can create and delete branches whose name starts with `todai/`, if rules limit it.

Whoever can read the repository can read all the team's files, and their history: deleting a ticket, or no longer sharing
a note, doesn't remove its previous versions. In an _internal_ repository, that's the whole company.

### Rules of the repository

None is needed: todai never commits to the team's branch, only through pull requests. You can add some, for a private
repository on a paid plan (GitHub Pro for a personal account, GitHub Team for an organization):

| Rule on the team's branch | What happens                                                                         |
| ------------------------- | ------------------------------------------------------------------------------------ |
| Require a pull request    | Nothing changes                                                                      |
| Require approvals         | **Merge now** leaves the pull request open, and tells why. A teammate approves it    |
| Require status checks     | The same until they pass, and for good if they never run on the team's files         |
| Require signed commits    | Avoid it: todai's commits aren't signed, only those that GitHub makes when it merges |
| Require a merge queue     | Not supported: the pull request stays open                                           |

Rules may not apply to the repository's administrators: include them if the team wants each change reviewed. todai only
changes your own notes, but GitHub lets anyone who can write to the repository change any file.

### Starting the team

1. Connect the workspace to GitHub: see [Connecting](#connecting). Its account is who you are for the team.
2. In **Settings › Team**, select **Create a team…**, then the repository, a folder and a name. This opens a pull request
   with only the team and you in it. Teammates can join once it's merged.
3. **Push** to share the workspace. The first time, all of it.
4. Each teammate connects a workspace to their own account, then selects **Join a team…**. This creates a new workspace
   with the team's tickets. Their first push adds them to the members.

At each push, choose **Merge now**, or **Request a review** to leave the pull request open for a teammate. When you and
the team changed the same field, todai asks which value to keep. Edits to different fields of a ticket are merged.

### How much it asks of GitHub

Little, out of the 5,000 requests that GitHub allows per hour. With 2,000 tickets of about 500 characters each, timed on
github.com in December 2026, the requests being counted on the simulated GitHub of the tests:

| Step                               | Requests | Time |
| ---------------------------------- | -------- | ---- |
| First push of the 2,000 tickets    | 31       | 31 s |
| First pull, by a teammate          | 26       | 17 s |
| Push of one change, merged at once | 17       | 12 s |
| Pull of one change                 | 6        | 3 s  |
| Pull without changes               | 2        | 1 s  |

### Testing with the real GitHub

The tests use a simulated GitHub. A few also run on the real one, only when asked: they write to a private repository,
which must be only for them, with the active account of `gh`. They leave their branches and pull requests there.

```bash
cd src-tauri && TODAI_TEST_REPOSITORY=owner/name cargo test real_repository -- --ignored --nocapture
```

The one about required reviews says `NOT CHECKED` if the repository can't have rules.

## GitHub links

Tickets can link to GitHub pull requests and issues, and to any other web page. Links work on their own: they open in
your browser, shown as `repo#number` (e.g. `todai#58`) or by their domain.

Connect a workspace to GitHub and its links also show where each one stands: open, draft, merged or closed, with its
checks and review for a pull request, and "Completed" or "Not planned" for an issue. Click a link for its details. A
ticket whose pull request is merged (or issue completed) offers "mark as done", but is never completed on its own.

### Connecting

todai goes through the [GitHub CLI](https://cli.github.com) (`gh`), and stores no token of its own:

1. Install it, e.g. `brew install gh`, then sign in with `gh auth login`.
2. In todai, open **Settings › Integrations**, pick the workspace, then **Connect GitHub** and one of `gh`'s accounts.

Each workspace has its own connection: one can use your own account, another your company's. todai only remembers which
account a workspace uses, and asks `gh` for its token when needed (kept in memory only). When todai finds `gh` missing,
or signed out of that account, the **Integrations** link in the side panel shows a dot: sign in again with
`gh auth login`, then **Check again**.

### What todai does with GitHub

- For links, it only reads, through GitHub's GraphQL API: up to 50 pull requests and issues per request, which costs 1 or 2 of the
  5,000 points GitHub allows per hour (shown on the GitHub card).
- While todai is open, the day's links are refreshed every 10 minutes and when you come back to it: open ones once
  fetched more than 5 minutes ago, merged or closed ones (or those of completed tickets) once a day. The calendar never
  fetches. **Behavior** settings, per workspace, can turn this off (links are then fetched when added, or refreshed from
  their details), along with "mark as done" and creating a ticket from a pasted link.
- What GitHub tells is kept in the workspace's database, so links show their last status offline. It's therefore in the
  workspace's backups too, titles of private pull requests and issues included, as the tickets' titles are. The
  connection itself isn't: a backup restored as a new workspace starts unconnected.

## Notion links

Tickets can also link to Notion pages, including the pages of a database, or to a whole database. Until the workspace is
connected to Notion, they open in your browser, titled from their URL.

Connect a workspace to Notion and its links also show each page's Status, in its Notion color, with a ring, dot or check
for its To-do, In progress or Complete group. A page is shown by its database's unique ID (e.g. `TOD-31`) if it has one,
else by its title. Click it for its database, tags, assignees, due date and when it was last edited, or to copy its ID. A ticket whose page is
in its Complete group offers "mark as done", but isn't completed on its own, unless it's synced with this page (see
[Tickets from Notion](#tickets-from-notion)). Pages in Notion's trash, or out of the
token's reach, show "In trash" or "No access".

### Connecting

todai uses a Notion personal access token, one per workspace:

1. In Notion's Developer portal, under **Personal access tokens**, select **New token**: capability **Notion API**,
   the Notion workspace the links point to, and the expiration you like. Copy it: Notion shows it only once.
2. In todai, open **Settings › Integrations**, pick the workspace, then **Connect Notion** and paste the token.

On Free and Business plans only Notion workspace owners can create tokens, unless an owner allows members (Notion's
**Settings › Connections**). Guests can't.

The token acts as you: todai sees what you see in that Notion workspace. It's kept in your macOS Keychain (service
`todai.notion`, the workspace's ID as account), never in the workspace's database or its backups: a backup restored as a
new workspace starts unconnected, and removing a workspace deletes its token. When Notion refuses the token (expired or
revoked) or it's missing from the Keychain, the **Integrations** link in the side panel shows a dot: paste a new one.

### What todai does with Notion

- It only reads, but for the [bulk edits](#bulk-edit-of-tickets) that you confirm: one request per page, plus one per
  database for its title and status groups, kept an hour. Notion allows each token 180 requests a minute
  (600 on Business and Enterprise plans); when it asks to wait, todai waits.
- Pages are refreshed as GitHub's links are: complete or trashed pages, and those of completed tickets, once a day.
- What Notion tells (titles, statuses, assignees' names, due dates) is kept in the workspace's database, so links show
  their last status offline. It's therefore in the workspace's backups too.
- A Status property's groups are recognized by their English names (To-do, In progress, Complete), else by their
  position.

### Chantiers from Notion

The chantiers of a workspace can come from a Notion database: in **Chantiers**, select **Import from Notion**, pick the
database and its columns once, then the chantiers to import. todai never changes them in Notion.

- Their name and their completion come from Notion, and are shared with the team. Their status, type, lead, due day and
  number of tickets are only kept in the workspace's database. Their color and their notes are only in todai.
- They're refreshed when a page of chantiers opens, then every 10 minutes while it stays open: only the pages that
  changed since the last time. **Refresh** reads all of them, as todai does once a day: this finds the pages that are
  gone.
- New pages matching the filters of your last import are suggested on top of the list.
- Tickets linked to a Notion page are offered to the chantier that this page is related to in Notion.
- An existing chantier can be linked to its page, or unlinked, from **Edit**.

For a database of about 500 chantiers, timed on notion.com in December 2026:

| Step                                 | Requests | Time     |
| ------------------------------------ | -------- | -------- |
| Reading all of them, e.g. to import  | 7        | 4 to 9 s |
| Finding what changed since last time | 2        | 1 s      |

Each linked chantier that the database doesn't give anymore takes one more request, once a day.

### Tickets from Notion

The tickets of a chantier linked to Notion can come from there too: on its page, turn on **Sync the tickets from
Notion**. The first time, todai suggests the database of the tickets and its columns, to confirm. It's one chantier at a
time, and todai only changes the tickets in Notion through the [bulk edits](#bulk-edit-of-tickets) that you confirm.

- All of them become tickets of the chantier, finished ones included. Their title, their completion, their chantier, and
  their weight if they have one, come from Notion: todai doesn't let you change them. Their day, sprint, assignee,
  description, tags and order are only in todai.
- The GitHub pull requests of a ticket in Notion become its links, and follow it: one removed there is removed here.
- Your tickets that already link to one of these pages can become the synced ones: you pick which. A new ticket is created
  for the others.
- On the page of the chantier, each of them has a button that opens its page in Notion.
- The backlog only has yours: those you're one of the people of in Notion, or assigned to in todai.
- They're refreshed when the page of the chantier opens, then every 5 minutes while it stays open: only those that changed
  since the last time. **Refresh** reads all of them, as todai does once a day.
- A ticket that leaves the chantier in Notion goes away, unless you used it, e.g. planned it: it then stays as a regular
  ticket. Turning the synchronization off does the same with all of them, once you confirm.
- The tickets of a chantier can be sorted by title or by status, as a list or as a board. The statuses follow Notion's
  order, unless you change it or hide some, or all at once, in **Configure statuses…**: for all the chantiers of the
  workspace, on this computer only.
- The progress bars of the chantiers and of the sprints show the completed tickets, then in a softer color those that are
  almost done, then with stripes those in progress. The ones whose status is `STABLE`, `PREPROD` or `PREPROD CHECK` are
  almost done, until you pick other statuses in **Configure statuses…** or in **Settings › Integrations**. A ticket that
  a teammate synced counts as almost done once your workspace has read its page too. The page of a chantier shows the
  same as a donut, with those to do: point at a part, or at its number, to highlight it. Point at a ticket of the list or
  of the board to light it up there.
- Cancelled tickets are apart, as fading dots after the bar: they count neither in the percentage nor in the number of
  tickets, even when Notion has their status as finished. `Annulation` is cancelled, until you pick other statuses at the
  same two places.
- These bars, the donut and their percentages depend on the weights of the tickets, in points. A ticket without one counts
  as the median of its sprint or chantier, or as any other if none has a weight.
- With a team, the synced tickets are shared as the others are, with the setup. Their status and their people in Notion
  stay in the workspace's database.

Timed on notion.com in December 2026, for chantiers with about 10 and 1,000 tickets:

| Step                                 | 10 tickets | 1,000 tickets           |
| ------------------------------------ | ---------- | ----------------------- |
| Reading all of them, to start        | 1.5 s      | 18 s, about 25 requests |
| Reading all of them again            | 1 s        | 8 s, about 25 requests  |
| Finding what changed since last time | 1 s        | 1 s, 2 requests         |

Each synced ticket that Notion doesn't give anymore takes one more request when todai reads all of them. The page of a
chantier shows its first 50 tickets left to do and its first 50 finished ones, then more on demand.

#### Bulk edit of tickets

In the list of a chantier or of a sprint, the square checkboxes select synced tickets, to change their status in Notion
at once, and also their sprint in that of a chantier. The round ones still complete your own tickets.

1. In **Settings › Integrations**, pick the column to change, among the Status and Select ones, and what it can be set
   to. It's the status of the tickets at first, with nothing to set it to. This is only for this workspace: it isn't
   shared with the team.
2. Select tickets (with Shift, up to another one), then their new status, their new sprint or both in the bar at the
   bottom, and **Review…**.
3. Check the changes, then write them to Notion: nothing changes there before.

- Only this column and the sprint change, 100 tickets at most at once, one after the other: you can stop between two.
- A ticket whose status or sprint changed in Notion since the last refresh is left as is, and listed. Those that couldn't
  be changed can be tried again.
- A status that completes the tickets in Notion completes them in todai too.
- The sprints offered are those [from Notion](#sprints-from-notion) that didn't end, and the previous one. The new one
  replaces the current one and the next ones of a ticket, which stays in those that ended.
- A ticket that only came with its sprint can leave todai once in another one, e.g. if the tickets of the new one aren't
  synced: todai tells how many before you confirm.
- The sprint can only be changed if the tickets have a single relation to the database of the sprints.
- It takes two requests per ticket. The token must be allowed to update the pages, as you must in Notion.

#### Tickets of a sprint

The tickets of a sprint can come from Notion as well, once its [sprints](#sprints-from-notion) do: turn on **Sync the
tickets from Notion** on its page. It works as for a chantier, with these differences:

- todai first asks which teams have their tickets in the sprint, from the relation of the tickets to your database of teams.
  Tickets without a team have their own line, and yours always arrive, whatever their team. The next sprint starts with the
  same teams ticked, and **Teams…** on the page of a sprint changes them. Tickets of a team you remove go away, except those
  you used.
- The teams of a sprint are shared at your next push, for all your teammates to get the same tickets. They need this
  version of todai to pull it.
- The integration of todai in Notion needs access to the database of the teams.
- The tickets of these teams arrive, whoever has them. **Mine** only shows yours, with their own progress: the synced
  ones you have in Notion, and the regular ones.
- Notion decides their sprint until it ends: the current one, else the next, for a ticket in several of them. You can move
  them once it ended.
- The chantiers of these tickets that you don't have are added, apart, in **From the sprints**. Each goes away once it has
  no ticket left, unless you select **Move to my chantiers** there or on its page. They can be filtered by lead.
- **Dismiss** takes one of these chantiers out of your lists, and its tickets keep it. Point at a chantier to select it,
  then more of them (up to another one with Shift), to dismiss or move them at once. **Show … dismissed**, below them,
  brings them back.
- A dismissed chantier isn't pushed to your team, who isn't told either. Its tickets still are.
- An ended sprint keeps its tickets, and is only refreshed when you ask. Those left to do go to the next sprint if it's
  synced and Notion has them there. todai offers to sync the next one from the last day.
- The tickets of the sprints have their own sort, for all of them.

Timed on notion.com in December 2026, for a sprint with about 500 tickets, whose 50 chantiers were to be added:

| Step                                              | Time |
| ------------------------------------------------- | ---- |
| Reading all of them and their chantiers, to start | 19 s |
| Reading all of them again                         | 5 s  |
| Finding what changed since last time              | 1 s  |

### Team View

**Team View** has two tabs. **Recap** shows who works on what in a sprint, from the [tickets of this sprint](#tickets-of-a-sprint) in Notion: a
column per person, by chantier or by status, or a grid of the people and the chantiers. **Constellation** draws the people
around their chantiers, for the sprint or for all the tickets of the chantiers. They only read the tickets.

- Pick its people in **Settings › Team**, among those who have tickets in Notion, and drag them to order the columns. They
  don't need todai nor GitHub. For someone who's also in your team, tell which member they are: the tickets assigned to
  them in todai are then in their column too.
- A ticket that several people have is in the column of each of them, and counts once in the total.
- Select a chantier to find it in every column. Dismissed ones are there too, but quieter.
- The bar of a chantier tells the almost done tickets apart, as on its page. Elsewhere in the recap, they're in progress.
- Cancelled tickets are fading dots after the bars, and hollow lights that go out along the lines of the Constellation.
- The ring of a chantier in the Constellation shows the same as its donut, for the whole chantier. Point at it to read it.
- With a team, the choice is shared at the next push, in `recap.json`: the Notion ID, the name and the GitHub username of
  each person, and their order. Neither their email nor their photo. The changes of two teammates are merged without a
  question: the last one wins if both changed the same person, or the order.

With 1,000 tickets, 30 people and 100 chantiers, it opens in 0.4 s.

### Sprints from Notion

The sprints of a workspace can come from Notion too: in **Sprints**, select **Get sprints from Notion**. todai
suggests the database that your chantiers, or their tickets, are related to, and its date columns, to confirm once. It
needs the [chantiers' database](#chantiers-from-notion) first, and never changes the sprints in Notion.

- The current sprint and the next three arrive on their own. Their name and their days come from Notion, and are shared
  with the team. Their goal and their tickets are only in todai, where you can still create your own sprints.
- An existing sprint with the same days becomes the one of Notion.
- They're refreshed once a day, and every 10 minutes while the page of the sprints stays open. **Refresh** does it now.
- A sprint whose page is gone from Notion goes away, unless you used it: you then choose to keep it as your own or to
  delete it. Ended ones without tickets nor goal are hidden.
- Your incomplete tickets that are in a current or next sprint in Notion are offered to it: move them all, choose, or
  leave them. No ticket changes sprint without you, unless you [sync the tickets](#tickets-of-a-sprint) of this sprint. In
  several sprints, it's the current one, else the soonest.
- These are the tickets assigned in Notion to the owner of the workspace's token: connect it with a token of your own.
- todai knows the sprints of your synced tickets, and of those that link to a page of the same database, once
  [tickets from Notion](#tickets-from-notion) are set up.

For a database of about 50 sprints, with 50 tickets in the current and next ones, timed on notion.com in December 2026:

| Step                                    | Requests | Time |
| --------------------------------------- | -------- | ---- |
| Finding the database and its columns    | 3        | 2 s  |
| Reading the sprints, to preview them    | 2        | 1 s  |
| Saving, or refreshing, with the tickets | 4        | 2 s  |

### When a page is done

By default, a page is done once its Status is in its Complete group. A database can use another column instead, e.g. a
Stage select whose Released and Won't do values mean done, or a Shipped checkbox: click one of its pages' links, then
**Change…** next to "Done when". Its pages then show that column's value, and offer "mark as done" once they hold one.
The rules are kept in the workspace (and its backups), one per database, and listed on the Notion card of
**Settings › Integrations**, where **Reset** goes back to Notion's Status. They follow renamed columns and values;
a rule whose column was deleted is ignored.
