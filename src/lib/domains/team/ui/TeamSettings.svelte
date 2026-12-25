<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import type { Workspace } from "#domains/workspaces";
import Badge from "#shared/ui/atoms/Badge.svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import IconTile from "#shared/ui/atoms/IconTile.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import ButtonGroup from "#shared/ui/molecules/ButtonGroup.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import DescriptionList from "#shared/ui/molecules/DescriptionList.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import List from "#shared/ui/organisms/List.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import SettingsGroup from "#shared/ui/wrappers/SettingsGroup.svelte";
import SettingsPage from "#shared/ui/wrappers/SettingsPage.svelte";
import { goto } from "$app/navigation";
import {
  createConfirmAccountMutation,
  createLeaveTeamMutation,
} from "../api/mutations";
import { openOnGitHub } from "../api/openOnGitHub";
import { teamQueryOptions } from "../api/queries";
import { countOf } from "../model/changes";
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
  <Link
    href={url}
    onclick={(event) => {
      event.preventDefault();
      openOnGitHub(url);
    }}>{label}</Link
  >
{/snippet}
{#snippet logo()}
  <IconTile icon={IconUsers} />
{/snippet}
{#snippet workspaceName()}
  <Text as="strong" level="strong" weight="medium">{workspace.name}</Text>
{/snippet}

<SettingsPage title="Team">
  {#snippet intro()}
    <Text level="muted">
      {#if team.data}
        The tickets, sprints, chantiers and tags of the workspace
        {@render workspaceName()} are shared with this team each time you push.
        Your notes stay private, but those that you choose to share.
      {:else}
        Share the workspace {@render workspaceName()} with your team, through a
        private GitHub repository: its tickets, sprints, chantiers and tags.
        Nothing is shared until you push, and your notes stay private unless you
        share them one by one.
      {/if}
    </Text>
  {/snippet}

  {#if leftOpen}
    {@const url = leftOpen}
    <InlineMessage
      tone="warning"
      title="Your last pull request is still open"
      action={{ label: "Got it", onClick: () => (leftOpen = null) }}
    >
      todai doesn't follow it anymore: merge it or close it
      {@render githubLink(url, "on GitHub")}.
    </InlineMessage>
  {/if}

  {#if team.isError}
    <ErrorBanner title="Could not load the team" error={team.error} />
  {:else if team.data === undefined}
    <LoadingState size="sm" label="Loading the team…" />
  {:else if team.data === null}
    <SettingsGroup
      title="This workspace is only yours"
      leading={logo}
      hint={workspace.githubLogin
        ? `Your team will know you as ${workspace.githubLogin}, your GitHub account.`
        : "Your team knows you by your GitHub account: connect this workspace to it first."}
    >
      <ButtonGroup>
        {#if workspace.githubLogin}
          <Button onclick={() => (purpose = "create")}>Create a team…</Button>
          <Button variant="secondary" onclick={() => (purpose = "join")}>
            Join a team…
          </Button>
        {:else}
          <Button onclick={connectGitHub}>Connect GitHub</Button>
        {/if}
      </ButtonGroup>
    </SettingsGroup>
  {:else}
    {@const { name, location, login, creationUrl } = team.data}
    {#snippet repository()}
      {@render githubLink(
        locationUrl(location),
        `${location.owner}/${location.name}`,
      )}
    {/snippet}
    <SettingsGroup
      title={name}
      leading={logo}
      hint={countOf(members.all.length, "member")}
      tone={change ? "warning" : undefined}
    >
      {#if change?.connected}
        <InlineMessage
          tone="warning"
          role="alert"
          title={`This workspace is now connected as ${change.connected}`}
        >
          Your team knows you as {change.linked}: nothing is synchronized until
          you confirm your new account, or connect the former one again.
          {#snippet action()}
            <Button
              size="sm"
              pending={confirmAccount.isPending}
              onclick={() => confirmAccount.mutate()}
            >
              Continue as {change.connected}
            </Button>
            <Button variant="ghost" size="sm" onclick={connectGitHub}>
              Change account…
            </Button>
          {/snippet}
        </InlineMessage>
      {:else if change}
        <InlineMessage
          tone="warning"
          role="alert"
          title="This workspace isn't connected to GitHub anymore"
        >
          Your team knows you as {change.linked}: nothing is synchronized until
          you connect it again.
          {#snippet action()}
            <Button size="sm" onclick={connectGitHub}>Connect GitHub</Button>
          {/snippet}
        </InlineMessage>
      {/if}
      {#if creationUrl}
        <InlineMessage tone="warning" title="Your teammates can't join yet">
          They can once the {@render githubLink(
            creationUrl,
            "pull request that creates the team",
          )} is merged.
          {#if refusal}GitHub didn't merge it: {refusal}{/if}
        </InlineMessage>
      {/if}

      <DescriptionList
        labelWidth="md"
        items={[
          { label: "Repository", value: repository },
          { label: "Branch", value: location.branch },
          {
            label: "Folder",
            value: location.folder || "Root of the repository",
          },
          { label: "You are", value: login },
        ]}
      />

      {#if !change}
        <SyncDetails />
      {/if}

      <Section aria-label="Members" divided>
        <!-- Its avatars are aligned with what's around it -->
        <List class="-mx-2">
          {#each members.all as member (member.login)}
            {@const memberName = members.nameOf(member.login)}
            {#snippet avatar()}
              <MemberAvatar name={memberName} />
            {/snippet}
            {#snippet you()}
              <Badge variant="outline" size="sm">You</Badge>
            {/snippet}
            <ListItem
              size="sm"
              inline
              leading={avatar}
              title={memberName}
              marks={members.isMe(member.login) ? you : undefined}
              detail={memberName === member.login ? undefined : member.login}
            />
          {/each}
        </List>
      </Section>

      <ButtonGroup>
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
          tone="danger"
          size="sm"
          class="ml-auto"
          title="This workspace keeps its tickets and notes, and the team keeps its files"
          disabled={leave.isPending}
          onclick={() => leave.mutate()}
        >
          Leave the team
        </ConfirmButton>
      </ButtonGroup>
    </SettingsGroup>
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
