<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import {
  describeProblem,
  NotionDoneRules,
  SyncedTicketsSettings,
} from "#domains/tickets";
import type { Workspace } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconDocument from "#shared/ui/icons/IconDocument.svelte";
import ButtonGroup from "#shared/ui/molecules/ButtonGroup.svelte";
import DescriptionList, {
  type Description,
} from "#shared/ui/molecules/DescriptionList.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import { createDisconnectNotionMutation } from "../api/mutations";
import { notionApiStatusQueryOptions } from "../api/queries";
import { notionConnectionState } from "../model/connection";
import IntegrationCard from "./IntegrationCard.svelte";
import NotionConnectModal from "./NotionConnectModal.svelte";

type NotionCardProps = {
  workspace: Workspace;
};
const { workspace }: NotionCardProps = $props();

const disconnect = createDisconnectNotionMutation();
// Notion's side: whose token it is, which also tells whether Notion still accepts it
const apiStatus = createQuery(() => ({
  ...notionApiStatusQueryOptions(workspace.id),
  enabled: !!workspace.notion,
}));
const connection = $derived(
  notionConnectionState(
    workspace.notion,
    workspace.notionAttention,
    apiStatus.data,
  ),
);
const problem = $derived(apiStatus.data?.problem ?? workspace.notionAttention);
const apiProblem = $derived(problem && describeProblem("notion", problem));
/** Whose token it is: as Notion last said, else as recorded when connected. */
const account = $derived(apiStatus.data?.account ?? workspace.notion);
const accountLabel = $derived(
  account &&
    ([account.name, account.email].filter(Boolean).join(" · ") ||
      `Notion user ${account.userId}`),
);

let showConnectModal = $state(false);

const details = $derived<Description[]>([
  { label: "Account", value: accountValue },
  {
    label: "Token",
    value: "Personal access token, kept in your macOS Keychain",
  },
  {
    label: "Notion",
    value: statusValue,
    tone: !apiStatus.data?.account && apiProblem ? "warning" : undefined,
  },
]);
</script>

{#snippet accountValue()}
  {accountLabel}
  {#if account?.workspaceName}
    <Text as="span" level="muted">· {account.workspaceName}</Text>
  {/if}
{/snippet}

{#snippet statusValue()}
  {#if apiStatus.data?.account}
    Accepts the token
  {:else if apiProblem}
    {apiProblem.label}
  {:else}
    <Text as="span" level="muted">
      {apiStatus.isError ? "Unknown" : "Asking Notion…"}
    </Text>
  {/if}
{/snippet}

<IntegrationCard
  name="Notion"
  subtitle="Pages and database items: status, assignees and due date"
  logo={IconDocument}
  state={connection}
  onConnect={() => (showConnectModal = true)}
>
  {#if workspace.notion}
    <DescriptionList items={details} labelWidth="md" />
    {#if problem?.kind === "token_refused"}
      <InlineMessage
        tone="warning"
        role="alert"
        title="Notion refused this workspace's token"
      >
        It expired, or was revoked in Notion. Create a new personal access token
        in Notion's Developer portal, then paste it here. Until then, this
        workspace's Notion links show their last known status.
      </InlineMessage>
    {:else if problem?.kind === "token_missing"}
      <InlineMessage
        tone="warning"
        role="alert"
        title="This workspace's token isn't in your Keychain anymore"
      >
        It was deleted from the Keychain, e.g. in Keychain Access. Paste it
        again, or a new one.
      </InlineMessage>
    {:else if apiProblem && problem?.kind !== "offline"}
      <InlineMessage tone="warning" role="alert" title="Notion refused to answer">
        {apiProblem.detail}
      </InlineMessage>
    {/if}
    <!-- Kept in the workspace's own database: only readable while it's the active one -->
    {#if workspace.isActive}
      <SyncedTicketsSettings />
      <NotionDoneRules />
    {:else}
      <Text size="small" level="muted">
        Switch to {workspace.name} to see when its Notion pages are done.
      </Text>
    {/if}
    <ButtonGroup>
      {#if connection === "attention"}
        <Button
          variant="secondary"
          size="sm"
          pending={apiStatus.isFetching}
          onclick={() => apiStatus.refetch()}
        >
          Check again
        </Button>
      {/if}
      <Button
        variant="secondary"
        size="sm"
        onclick={() => (showConnectModal = true)}
      >
        {connection === "attention" ? "Paste a new token…" : "Replace token…"}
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
      Notion links still open in your browser, titled from their URL. Connect
      this workspace to see each page's status, assignees and due date.
    </Text>
  {/if}

  {#if disconnect.isError}
    <ErrorBanner
      title="Could not disconnect from Notion"
      error={disconnect.error}
      onDismiss={() => disconnect.reset()}
    />
  {/if}
</IntegrationCard>
<NotionConnectModal bind:show={showConnectModal} {workspace} />
