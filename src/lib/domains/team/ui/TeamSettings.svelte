<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import type { Workspace } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import SettingsPage from "#shared/ui/wrappers/SettingsPage.svelte";
import { goto } from "$app/navigation";
import {
  createConfirmAccountMutation,
  createLeaveTeamMutation,
} from "../api/mutations";
import { openOnGitHub } from "../api/openOnGitHub";
import { teamQueryOptions } from "../api/queries";
import { locationUrl } from "../model/locations";
import { accountChange } from "../model/members";
import { createTeamMembers } from "../state/teamMembers.svelte";
import MemberAvatar from "./MemberAvatar.svelte";
import SyncDetails from "./SyncDetails.svelte";
import TeamModal from "./TeamModal.svelte";

type TeamSettingsProps = {
  /** The active one: a workspace is only synchronized while it's open. */
  workspace: Workspace;
  /** What else is about the team, below it. */
  children?: Snippet;
};
const { workspace, children }: TeamSettingsProps = $props();

const team = createQuery(() => teamQueryOptions);
const members = createTeamMembers();
const change = $derived(accountChange(team.data, workspace));

let purpose = $state<"create" | "join" | "move" | null>(null);
/** The pull request that stays open where nothing follows it anymore. */
let leftOpen = $state<string | null>(null);
/** Why GitHub didn't merge the pull request of the new team, if that was asked. */
let refusal = $state<string | null>(null);

const confirmAccount = createConfirmAccountMutation({
  onSuccess: (url) => (leftOpen = url),
});
const leave = createLeaveTeamMutation({
  onSuccess: (url) => (leftOpen = url),
});
const connectGitHub = () =>
  goto(`/settings/integrations?workspace=${workspace.id}`);
</script>

{#snippet githubLink(url: string, label: string)}
  <a
    href={url}
    onclick={(event) => {
      event.preventDefault();
      openOnGitHub(url);
    }}>{label}</a
  >
{/snippet}

<SettingsPage>
  {#snippet title()}
    Team
  {/snippet}
  <div class="content">
    <p class="intro">
      {#if team.data}
        The tickets, sprints, chantiers and tags of the workspace
        <strong>{workspace.name}</strong> are shared with this team each time you
        push. Your notes stay private, but those that you choose to share.
      {:else}
        Share the workspace <strong>{workspace.name}</strong> with your team,
        through a private GitHub repository: its tickets, sprints, chantiers and
        tags. Nothing is shared until you push, and your notes stay private
        unless you share them one by one.
      {/if}
    </p>

    {#if leftOpen}
      <div class="notice" role="status">
        <p class="notice-title">Your last pull request is still open</p>
        <p>
          todai doesn't follow it anymore: merge it or close it
          {@render githubLink(leftOpen, "on GitHub")}.
        </p>
        <div>
          <Button variant="secondary" size="sm" onclick={() => (leftOpen = null)}>
            Got it
          </Button>
        </div>
      </div>
    {/if}

    {#if team.isError}
      <ErrorBanner title="Could not load the team" error={team.error} />
    {:else if team.data === undefined}
      <p class="hint" role="status">Loading the team…</p>
    {:else if team.data === null}
      <article class="card">
        <header class="header">
          <span class="logo"><IconUsers /></span>
          <div class="heading">
            <h3 class="name">This workspace is only yours</h3>
            <p class="subtitle">
              {#if workspace.githubLogin}
                Your team will know you as {workspace.githubLogin}, your GitHub
                account.
              {:else}
                Your team knows you by your GitHub account: connect this
                workspace to it first.
              {/if}
            </p>
          </div>
        </header>
        <div class="actions">
          {#if workspace.githubLogin}
            <Button onclick={() => (purpose = "create")}>Create a team…</Button>
            <Button variant="secondary" onclick={() => (purpose = "join")}>
              Join a team…
            </Button>
          {:else}
            <Button onclick={connectGitHub}>Connect GitHub</Button>
          {/if}
        </div>
      </article>
    {:else}
      {@const { name, location, login, creationUrl } = team.data}
      <article class={["card", change && "attention"]}>
        <header class="header">
          <span class="logo"><IconUsers /></span>
          <div class="heading">
            <h3 class="name">{name}</h3>
            <p class="subtitle">
              {members.all.length}
              {members.all.length === 1 ? "member" : "members"}
            </p>
          </div>
        </header>

        {#if change}
          <div class="notice" role="alert">
            {#if change.connected}
              <p class="notice-title">
                This workspace is now connected as {change.connected}
              </p>
              <p>
                Your team knows you as {change.linked}: nothing is synchronized
                until you confirm your new account, or connect the former one
                again.
              </p>
              <div class="actions">
                <Button
                  size="sm"
                  disabled={confirmAccount.isPending}
                  onclick={() => confirmAccount.mutate()}
                >
                  {confirmAccount.isPending
                    ? "Checking…"
                    : `Continue as ${change.connected}`}
                </Button>
                <Button variant="ghost" size="sm" onclick={connectGitHub}>
                  Change account…
                </Button>
              </div>
            {:else}
              <p class="notice-title">
                This workspace isn't connected to GitHub anymore
              </p>
              <p>
                Your team knows you as {change.linked}: nothing is synchronized
                until you connect it again.
              </p>
              <div>
                <Button size="sm" onclick={connectGitHub}>Connect GitHub</Button>
              </div>
            {/if}
          </div>
        {/if}
        {#if creationUrl}
          <div class="notice" role="status">
            <p class="notice-title">Your teammates can't join yet</p>
            <p>
              They can once the {@render githubLink(
                creationUrl,
                "pull request that creates the team",
              )} is merged.
              {#if refusal}GitHub didn't merge it: {refusal}{/if}
            </p>
          </div>
        {/if}

        <dl class="details">
          <dt>Repository</dt>
          <dd>
            {@render githubLink(
              locationUrl(location),
              `${location.owner}/${location.name}`,
            )}
          </dd>
          <dt>Branch</dt>
          <dd>{location.branch}</dd>
          <dt>Folder</dt>
          <dd>{location.folder || "Root of the repository"}</dd>
          <dt>You are</dt>
          <dd>{login}</dd>
        </dl>

        {#if !change}
          <SyncDetails />
        {/if}

        <section aria-label="Members">
          <ul class="members">
            {#each members.all as member (member.login)}
              {@const memberName = members.nameOf(member.login)}
              <li class="member">
                <MemberAvatar name={memberName} />
                <span class="member-name">{memberName}</span>
                {#if memberName !== member.login}
                  <span class="member-login">{member.login}</span>
                {/if}
                {#if members.isMe(member.login)}
                  <span class="tag">You</span>
                {/if}
              </li>
            {/each}
          </ul>
        </section>

        <div class="actions">
          <Button
            variant="secondary"
            size="sm"
            disabled={!!change}
            onclick={() => (purpose = "move")}
          >
            Move…
          </Button>
          {#if workspace.githubLogin}
            <Button variant="secondary" size="sm" onclick={() => (purpose = "join")}>
              Join another team…
            </Button>
          {/if}
          <ConfirmButton
            variant="ghost"
            size="sm"
            class="ml-auto text-red-400!"
            title="This workspace keeps its tickets and notes, and the team keeps its files"
            disabled={leave.isPending}
            onclick={() => leave.mutate()}
          >
            Leave the team
          </ConfirmButton>
        </div>
      </article>
    {/if}

    {#if confirmAccount.isError}
      <ErrorBanner
        title="Could not confirm your account"
        error={confirmAccount.error}
        onDismiss={() => confirmAccount.reset()}
      />
    {/if}
    {#if leave.isError}
      <ErrorBanner
        title="Could not leave the team"
        error={leave.error}
        onDismiss={() => leave.reset()}
      />
    {/if}
    {@render children?.()}
  </div>
</SettingsPage>
<!-- Only while shown: it starts over each time -->
{#if purpose}
  <TeamModal
    bind:show={() => purpose !== null, (show) => {
      if (!show) purpose = null;
    }}
    {purpose}
    {workspace}
    onCreated={(creation) => (refusal = creation.refusal)}
    onMoved={(url) => (leftOpen = url)}
  />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .content {
    @apply mx-auto flex w-full max-w-3xl flex-col gap-4 pt-4;
  }

  .intro {
    @apply text-sm/6 text-slate-400;
    strong {
      @apply font-medium text-white;
    }
  }

  .hint {
    @apply text-sm/5 text-slate-400;
  }

  a {
    @apply font-medium text-pink-400 underline underline-offset-2 hover:text-pink-300;
  }

  /* As the integrations' cards */
  .card {
    @apply flex flex-col gap-4 rounded-xl bg-white/3 p-4 ring-1 ring-white/10;

    &.attention {
      @apply ring-amber-400/35;
    }
  }

  .header {
    @apply flex items-center gap-3;
  }

  .logo {
    @apply grid size-9 shrink-0 place-items-center rounded-lg bg-white/6 text-white ring-1 ring-white/10 ring-inset;

    > :global(svg) {
      @apply size-4.5;
    }
  }

  .heading {
    @apply min-w-0 flex-1;
  }

  .name {
    @apply truncate text-[15px]/[22px] font-semibold text-white;
  }

  .subtitle {
    @apply text-xs/4 text-slate-400;
  }

  .notice {
    @apply flex flex-col gap-1.5 rounded-lg bg-amber-400/8 p-3 text-[13px]/5 text-slate-300 ring-1 ring-amber-400/30;
  }

  .notice-title {
    @apply text-sm/5 font-medium text-white;
  }

  .details {
    @apply grid grid-cols-[7.5rem_minmax(0,1fr)] gap-x-3 gap-y-1 text-[13px]/5;

    dt {
      @apply text-slate-400;
    }

    dd {
      @apply truncate text-white;
    }
  }

  .members {
    @apply flex flex-col gap-2 border-t border-white/5 pt-4;
  }

  .member {
    @apply flex items-center gap-2 text-sm/5;
  }

  .member-name {
    @apply min-w-0 truncate text-white;
  }

  .member-login {
    @apply text-xs/5 text-slate-400;
  }

  .tag {
    @apply shrink-0 rounded px-1.5 text-[11px]/[18px] font-semibold text-slate-300 ring-1 ring-white/15;
  }

  .actions {
    @apply flex flex-wrap items-center gap-2;
  }
</style>
