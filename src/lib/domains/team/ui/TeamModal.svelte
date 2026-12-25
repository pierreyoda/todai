<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Workspace } from "#domains/workspaces";
import { WorkspacePathField } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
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
  if (pending) return false;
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

const onsubmit = (event: SubmitEvent) => {
  event.preventDefault();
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
  if (!repository) return check.isPending ? "Checking…" : "Continue";
  switch (purpose) {
    case "create":
      return create.isPending ? "Creating…" : "Create the team";
    case "join":
      return join.isPending ? "Joining…" : "Join the team";
    case "move":
      return move.isPending ? "Moving…" : "Move the team";
  }
});
</script>

<Modal bind:show>
  {#snippet header()}
    {TITLES[purpose]}
  {/snippet}
  <form id={formId} class="body" {onsubmit}>
    {#if !repository}
      <p class="intro">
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
      </p>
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
      <div class="repository">
        <p class="repository-name">
          {repository.owner}/{repository.name}
          <span class="branch">on {repository.branch}</span>
        </p>
        <Button
          variant="ghost"
          size="xs"
          disabled={pending}
          onclick={changeRepository}
        >
          Change
        </Button>
      </div>
      {#if !repository.canWrite}
        <div class="notice" role="alert">
          <p class="notice-title">You can't push to this repository</p>
          <p>
            Each member needs write access to it. Ask one of its administrators,
            then check it again.
          </p>
        </div>
      {/if}
      {#if repository.isInternal}
        <div class="notice" role="status">
          <p class="notice-title">Your whole company can read it</p>
          <p>
            This repository is internal: all the members of {repository.owner}'s
            company can read the team's tickets, not only your team.
          </p>
        </div>
      {/if}

      <TeamFolderField {repository} creating={purpose === "create"} bind:folder />

      {#if purpose === "create"}
        {#if existingTeam}
          <div class="notice" role="status">
            <p class="notice-title">
              The team “{existingTeam.name}” is already in this folder
            </p>
            <p>Join it in a new workspace, or choose another folder.</p>
            <div>
              <Button
                variant="secondary"
                size="sm"
                onclick={() => (purpose = "join")}
              >
                Join “{existingTeam.name}”
              </Button>
            </div>
          </div>
        {:else}
          <FieldText bind:value={teamName} label="Team name" autocomplete="off" />
          <fieldset class="choices">
            <legend class="label">What your team will read</legend>
            <FieldCheckbox
              color="pink"
              label={scope.data
                ? `Share this whole workspace: ${describeScope(scope.data)}`
                : "Share this whole workspace"}
              description="With all their content, and those you add later. Shared by your first push, not before. Your notes stay private, unless you share them one by one."
              bind:checked={confirmed}
            />
          </fieldset>
          <FieldCheckbox
            color="pink"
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
  </form>
  {#snippet actions()}
    <Button variant="ghost" onclick={close}>Cancel</Button>
    <Button type="submit" form={formId} disabled={!ready}>{submitLabel}</Button>
  {/snippet}
</Modal>

<style lang="postcss">
  @reference "tailwindcss";

  .body {
    @apply flex flex-col gap-4;
  }

  .intro {
    @apply text-sm/6 text-slate-400;
  }

  .repository {
    @apply flex items-center justify-between gap-3 rounded-lg bg-white/3 py-1.5 pr-1.5 pl-3 ring-1 ring-white/10;
  }

  .repository-name {
    @apply min-w-0 truncate text-sm/5 font-medium text-white;
  }

  .branch {
    @apply font-normal text-slate-400;
  }

  .notice {
    @apply flex flex-col gap-1 rounded-lg bg-amber-400/8 p-3 text-[13px]/5 text-slate-300 ring-1 ring-amber-400/30;
  }

  .notice-title {
    @apply text-sm/5 font-medium text-white;
  }

  .choices {
    @apply m-0 flex flex-col gap-3 border-0 p-0;
  }

  /* As the fields' labels */
  .label {
    @apply mb-2 p-0 text-sm/5 font-medium text-slate-300;
  }
</style>
