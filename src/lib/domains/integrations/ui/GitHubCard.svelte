<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { describeProblem } from "#domains/tickets";
import type { Workspace } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import Code from "#shared/ui/atoms/Code.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconPullRequest from "#shared/ui/icons/IconPullRequest.svelte";
import ButtonGroup from "#shared/ui/molecules/ButtonGroup.svelte";
import DescriptionList, {
  type Description,
} from "#shared/ui/molecules/DescriptionList.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import { formatTime } from "#shared/utils/timestamps.ts";
import {
  createDisconnectGitHubMutation,
  createRefindGhMutation,
} from "../api/mutations";
import {
  ghStatusQueryOptions,
  githubApiStatusQueryOptions,
} from "../api/queries";
import { githubConnectionState } from "../model/connection";
import GitHubConnectModal from "./GitHubConnectModal.svelte";
import IntegrationCard from "./IntegrationCard.svelte";

type GitHubCardProps = {
  workspace: Workspace;
};
const { workspace }: GitHubCardProps = $props();

const ghStatus = createQuery(() => ghStatusQueryOptions);
const refind = createRefindGhMutation();
const disconnect = createDisconnectGitHubMutation();
const connection = $derived(
  githubConnectionState(workspace.githubLogin, ghStatus.data),
);
const needsAttention = $derived(
  connection === "signed_out" || connection === "gh_missing",
);
const cardState = $derived(
  connection === "connected"
    ? "connected"
    : needsAttention
      ? "attention"
      : connection === "checking"
        ? "checking"
        : "not_connected",
);
// GitHub's side, once the GitHub CLI's is fine: which also tells whether GitHub accepts its token
const apiStatus = createQuery(() => ({
  ...githubApiStatusQueryOptions(workspace.id),
  enabled: connection === "connected",
}));
const rateLimit = $derived(apiStatus.data?.rateLimit);
const apiProblem = $derived(
  apiStatus.data?.problem && describeProblem("github", apiStatus.data.problem),
);

let showConnectModal = $state(false);

const details = $derived.by(() => {
  const items: Description[] = [
    {
      label: "Account",
      value: `${workspace.githubLogin}, from the GitHub CLI`,
    },
  ];
  if (ghStatus.data?.path) items.push({ label: "GitHub CLI", value: ghPath });
  if (connection === "connected") {
    items.push({
      label: "Rate limit",
      value: rateLimitValue,
      tone: !rateLimit && apiProblem ? "warning" : undefined,
    });
  }
  return items;
});
</script>

{#snippet ghPath()}
  <Code wrap>{ghStatus.data?.path}</Code>
{/snippet}

{#snippet rateLimitValue()}
  {#if rateLimit}
    {rateLimit.remaining.toLocaleString("en-US")} of
    {rateLimit.limit.toLocaleString("en-US")} points left, until
    {formatTime(rateLimit.resetAt)}
  {:else if apiProblem}
    {apiProblem.label}
  {:else}
    <Text as="span" level="muted">
      {apiStatus.isError ? "Unknown" : "Asking GitHub…"}
    </Text>
  {/if}
{/snippet}

<IntegrationCard
  name="GitHub"
  subtitle="Pull requests and issues: state, checks and reviews"
  logo={IconPullRequest}
  state={cardState}
  onConnect={() => (showConnectModal = true)}
>
  {#if workspace.githubLogin}
    <DescriptionList items={details} labelWidth="md" />
    {#if apiProblem && apiStatus.data?.problem?.kind !== "offline"}
      <InlineMessage tone="warning" role="alert" title="GitHub refused to answer">
        {apiProblem.detail}
      </InlineMessage>
    {/if}
    {#if connection === "signed_out"}
      <InlineMessage
        tone="warning"
        role="alert"
        title="The GitHub CLI isn't signed in to {workspace.githubLogin} anymore"
      >
        Sign in again in a terminal with <Code>gh auth login</Code>, then check
        again. Until then, this workspace's links only show what their URL tells.
      </InlineMessage>
    {:else if connection === "gh_missing"}
      <InlineMessage
        tone="warning"
        role="alert"
        title="The GitHub CLI wasn't found"
      >
        Install it (<Code>brew install gh</Code>), sign in with
        <Code>gh auth login</Code>, then check again.
      </InlineMessage>
    {/if}
    <ButtonGroup>
      {#if needsAttention}
        <Button
          variant="secondary"
          size="sm"
          pending={refind.isPending}
          onclick={() => refind.mutate()}
        >
          Check again
        </Button>
      {/if}
      <Button
        variant="secondary"
        size="sm"
        onclick={() => (showConnectModal = true)}
      >
        Change account…
      </Button>
      <Button
        variant="ghost"
        tone="danger"
        size="sm"
        class="ml-auto"
        pending={disconnect.isPending}
        onclick={() => disconnect.mutate(workspace)}
      >
        Disconnect
      </Button>
    </ButtonGroup>
  {:else}
    <Text level="muted">
      Pull request and issue links still open in your browser, shown as
      repo#number. Connect this workspace to see whether they're merged,
      reviewed and green.
    </Text>
  {/if}

  {#if ghStatus.isError}
    <ErrorBanner title="Could not ask the GitHub CLI" error={ghStatus.error} />
  {/if}
  {#if refind.isError}
    <ErrorBanner
      title="Could not ask the GitHub CLI"
      error={refind.error}
      onDismiss={() => refind.reset()}
    />
  {/if}
  {#if disconnect.isError}
    <ErrorBanner
      title="Could not disconnect from GitHub"
      error={disconnect.error}
      onDismiss={() => disconnect.reset()}
    />
  {/if}
</IntegrationCard>
<GitHubConnectModal bind:show={showConnectModal} {workspace} />
