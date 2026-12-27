# OpenSpec

This folder holds the specifications of the todai application.
We write a specification before we change the application.

## Rule

Each evolution of the application needs a specification first.
An evolution is a new feature, a change of behavior, or a removal.
A bug fix that restores the documented behavior does not need a new specification.
Do not start the code before the team approves the specification.

On `main`, each folder in `openspec/changes/` is approved. Its `tasks.md` tells if there is work to do.
The file [WORKFLOW.md](WORKFLOW.md) explains the states and the approval.

## Folder structure

- `openspec/specs/`: the current specifications. One folder holds one capability.
- `openspec/changes/`: the proposed changes. One folder holds one change.
- `openspec/changes/archive/`: the changes that are complete.

## Workflow

1. Create a folder in `openspec/changes/`. Use a short name in kebab-case.
2. Write `proposal.md`. Explain why you make the change and what changes.
3. If the change needs technical decisions, write `design.md`. A specification of an interface names the components of the [component catalog](../src/lib/shared/ui/README.md) that it uses.
4. Write the delta specifications in `specs/<capability>/spec.md` inside the change folder.
5. Write `tasks.md`. Make a checklist of the work.
6. Open a pull request with the specification files. Ask for a review.
7. After approval, merge the pull request. Then do the tasks. Mark each task when it is done.
8. After the release, merge the delta specifications into `openspec/specs/`. Move the change folder to `openspec/changes/archive/`.

## Specification format

Write each requirement and each scenario as follows:

```
### Requirement: <name>

The application SHALL <behavior>.

#### Scenario: <name>

- WHEN <condition>
- THEN <result>
```

Each requirement has at least one scenario.

## Writing rules

New text in every Markdown file of this repository follows [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/). All the text of a document that already follows it does too.

- Write short sentences. Use 20 words at most.
- Write one instruction in each sentence.
- Use the active voice and the present tense.
- Put the condition before the instruction.
- Use one word for one meaning. Use the same term for the same thing.
- Do not use idioms, slang, or phrasal verbs.
- Do not change code identifiers, file paths, or command names.
