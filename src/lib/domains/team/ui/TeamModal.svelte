<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Workspace } from "#domains/workspaces";
import { WorkspacePathField } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldSet from "#shared/ui/molecules/FieldSet.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Form from "#shared/ui/organisms/Form.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import { isValidPath } from "#shared/utils/paths.ts";
import {
  createCheckRepositoryMutation,
  createCreateTeamMutation,
  createJoinTeamMutation,
  createMoveTeamMutation,
} from "../api/mutations";
import { sharedScopeQueryOptions } from "../api/queries";
import { locationIn, teamIn } from "../model/locations";
import { describeScope } from "../model/members";
import type { TeamCreation, TeamRepository } from "../model/types";
import TeamFolderField from "./TeamFolderField.svelte";

type Purpose = "create" | "join" | "move";

type TeamModalProps = {
  /** Bindable. Rendered only while shown: it starts over each time. */
  show: boolean;
  /**
   * What the folder to choose is for: sharing the active workspace with a new team, joining a team in a new workspace,
   * or following the workspace's team to a copy of its folder.
   */
  purpose: Purpose;
  /** The active one. */
  workspace: Workspace;
  onCreated?: (creation: TeamCreation) => void;
  /** With the URL of the pull request left open, if any. */
  onMoved?: (leftOpen: string | null) => void;
};
let {
  show = $bindable(),
  purpose: initialPurpose,
  workspace,
  onCreated,
  onMoved,
}: TeamModalProps = $props();

// svelte-ignore state_referenced_locally: only what it starts with, as a team found while creating one can be joined
let purpose = $state(initialPurpose);
const TITLES: Record<Purpose, string> = {
  create: "Create a team",
  join: "Join a team",
  move: "Move the team",
};

const formId = $props.id();
const close = () => (show = false);

// First step: the repository
let repositoryText = $state("");
let branch = $state("");
/** Once checked: the second step is then shown. */
let repository = $state<TeamRepository | null>(null);
const check = createCheckRepositoryMutation({
  onSuccess: (checked) => {
    repository = checked;
    folder = purpose === "create" ? "todai" : (checked.teams[0]?.folder ?? "");
  },
});
const changeRepository = () => {
  repository = null;
  for (const mutation of [check, create, join, move]) mutation.reset();
};

// Second step: the folder in it, and what's particular to the purpose
let folder = $state("");
const existingTeam = $derived(repository && teamIn(repository, folder));

// svelte-ignore state_referenced_locally: only what it starts with
let teamName = $state(workspace.name);
let merge = $state(true);
let confirmed = $state(false);
const scope = createQuery(() => ({
  ...sharedScopeQueryOptions,
  enabled: purpose === "create",
}));
const create = createCreateTeamMutation({
  onSuccess: (creation) => {
    onCreated?.(creation);
    close();
  },
});

/** Edited by the user, else named after the team. */
let typedWorkspaceName = $state<string | null>(null);
const workspaceName = $derived(typedWorkspaceName ?? existingTeam?.name ?? "");
let path = $state("");
let pickingPath = $state(false);
const join = createJoinTeamMutation({ onSuccess: close });

const move = createMoveTeamMutation({
  onSuccess: (leftOpen) => {
    onMoved?.(leftOpen);
    close();
  },
});

const pending = $derived(
  check.isPending || create.isPending || join.isPending || move.isPending,
);
const error = $derived(
  [create, join, move].find((mutation) => mutation.isError)?.error,
);
const ready = $derived.by(() => {
  if (!repository) return repositoryText.trim() !== "";
  if (!repository.canWrite) return false;
  switch (purpose) {
    case "create":
      return confirmed && !existingTeam && teamName.trim() !== "";
    case "join":
      return workspaceName.trim() !== "" && !pickingPath && isValidPath(path);
    case "move":
      return true;
  }
});

const onSubmit = () => {
  if (!ready) return;
  if (!repository) {
    check.mutate({
      repository: repositoryText,
      branch: branch.trim() || undefined,
    });
    return;
  }
  const location = locationIn(repository, folder);
  switch (purpose) {
    case "create":
      create.mutate({ name: teamName, location, merge });
      break;
    case "join":
      join.mutate({ name: workspaceName, path, location });
      break;
    case "move":
      move.mutate(location);
      break;
  }
};
const submitLabel = $derived.by(() => {
  if (!repository) return "Continue";
  switch (purpose) {
    case "create":
      return "Create the team";
    case "join":
      return "Join the team";
    case "move":
      return "Move the team";
  }
});
</script>

<Modal
  title={TITLES[purpose]}
  bind:show>
  <Form id={formId} {pending} {onSubmit}>
    {#if !repository}
      <Text level="muted">
        {#if purpose === "create"}
          A team shares its tickets as files, in a folder of a private GitHub
          repository. A repository only for them is best: in the one of a
          project, each push can start its workflows.
        {:else if purpose === "join"}
          Ask your team where its folder is. It opens in a new workspace: this
          one stays as it is.
        {:else}
          To where the team's folder was copied, with its files. Your changes
          that aren't pushed yet are kept.
        {/if}
      </Text>
      <FieldText
        bind:value={repositoryText}
        label="Repository"
        placeholder="owner/name, or its URL"
        autocomplete="off"
        spellcheck={false}
      />
      <FieldText
        bind:value={branch}
        label="Branch (optional)"
        placeholder="Its default branch"
        autocomplete="off"
        spellcheck={false}
      />
    {:else}
      <ListItem
        as="div"
        variant="card"
        inline
        title={`${repository.owner}/${repository.name}`}
        detail={`on ${repository.branch}`}
      >
        {#snippet trailing()}
          <Button
            variant="ghost"
            size="xs"
            disabled={pending}
            onclick={changeRepository}
          >
            Change
          </Button>
        {/snippet}
      </ListItem>
      {#if !repository.canWrite}
        <InlineMessage
          tone="warning"
          role="alert"
          title="You can't push to this repository"
        >
          Each member needs write access to it. Ask one of its administrators,
          then check it again.
        </InlineMessage>
      {/if}
      {#if repository.isInternal}
        <InlineMessage tone="warning" title="Your whole company can read it">
          This repository is internal: all the members of {repository.owner}'s
          company can read the team's tickets, not only your team.
        </InlineMessage>
      {/if}

      <TeamFolderField {repository} creating={purpose === "create"} bind:folder />

      {#if purpose === "create"}
        {#if existingTeam}
          <InlineMessage
            tone="warning"
            title={`The team “${existingTeam.name}” is already in this folder`}
          >
            Join it in a new workspace, or choose another folder.
            {#snippet action()}
              <Button
                variant="secondary"
                size="sm"
                onclick={() => (purpose = "join")}
              >
                Join “{existingTeam.name}”
              </Button>
            {/snippet}
          </InlineMessage>
        {:else}
          <FieldText bind:value={teamName} label="Team name" autocomplete="off" />
          <FieldSet legend="What your team will read">
            <FieldCheckbox
              label={scope.data
                ? `Share this whole workspace: ${describeScope(scope.data)}`
                : "Share this whole workspace"}
              description="With all their content, and those you add later. Shared by your first push, not before. Your notes stay private, unless you share them one by one."
              bind:checked={confirmed}
            />
          </FieldSet>
          <FieldCheckbox
            label="Merge its pull request at once"
            description="It creates the team, with only you in it. Your teammates can join once it's merged."
            bind:checked={merge}
          />
        {/if}
      {:else if purpose === "join"}
        <FieldText
          bind:value={() => workspaceName, (name) => (typedWorkspaceName = name)}
          label="Name of the new workspace"
          autocomplete="off"
        />
        <WorkspacePathField
          bind:path
          bind:picking={pickingPath}
          name={workspaceName}
        />
      {/if}
    {/if}

    {#if check.isError}
      <ErrorBanner
        title="This repository can't be used"
        error={check.error}
        onDismiss={() => check.reset()}
      />
    {/if}
    {#if error}
      <ErrorBanner
        title={`Could not ${purpose} the team`}
        {error}
        onDismiss={() => {
          for (const mutation of [create, join, move]) mutation.reset();
        }}
      />
    {/if}
  </Form>
  {#snippet actions()}
    <Button variant="ghost" onclick={close}>Cancel</Button>
    <Button type="submit" form={formId} disabled={!ready} {pending}>
      {submitLabel}
    </Button>
  {/snippet}
</Modal>
