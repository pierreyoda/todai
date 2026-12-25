<script lang="ts">
import { untrack } from "svelte";
import { openLink } from "#domains/tickets";
import type { Workspace } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldSecret from "#shared/ui/molecules/FieldSecret.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import Steps from "#shared/ui/molecules/Steps.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Form from "#shared/ui/organisms/Form.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import { createConnectNotionMutation } from "../api/mutations";

type NotionConnectModalProps = {
  /** Bindable. */
  show: boolean;
  workspace: Workspace;
  /** Once Notion accepted the token. */
  onConnected?: () => void;
};
let {
  show = $bindable(),
  workspace,
  onConnected,
}: NotionConnectModalProps = $props();

/** Where personal access tokens are created. */
const DEVELOPER_PORTAL_URL = "https://www.notion.so/profile/integrations";

const formId = $props.id();
const warningId = `${formId}-warning`;
const connect = createConnectNotionMutation();

let input = $state<HTMLInputElement>();
let token = $state("");
let revealed = $state(false);
/** Replacing the token of a workspace already connected, rather than connecting it. */
const replacing = $derived(!!workspace.notion);
const accountName = $derived(
  workspace.notion?.name ?? workspace.notion?.email ?? "its Notion user",
);

// Blank each time it's opened, ready to paste into
$effect(() => {
  if (!show) return;
  untrack(() => {
    token = "";
    revealed = false;
    connect.reset();
  });
  // Once the dialog is shown, which would otherwise focus its close button
  setTimeout(() => input?.focus());
});

/** Why Notion didn't vouch for the token last tried, if so. */
const refusal = $derived(
  connect.data?.kind === "not_connected" ? connect.data.problem : undefined,
);
const refused = $derived(refusal?.kind === "token_refused");
const canSubmit = $derived(token.trim() !== "" && !connect.isPending);

const onSubmit = () => {
  if (!canSubmit) return;
  connect.mutate(
    { workspace, token },
    {
      onSuccess: (outcome) => {
        if (outcome.kind !== "connected") return;
        show = false;
        onConnected?.();
      },
    },
  );
};
</script>

{#snippet nameStep()}
  Name it, e.g. <Text as="strong" level="strong">todai · {workspace.name}</Text>
{/snippet}

{#snippet capabilityStep()}
  Capability: <Text as="strong" level="strong">Notion API</Text>
{/snippet}

<Modal
  title={replacing
    ? `Replace Notion's token for ${workspace.name}`
    : `Connect Notion to ${workspace.name}`}
  bind:show
>
  {#if replacing}
    <Text level="muted">
      {workspace.name} is connected as
      <Text as="span" level="strong">{accountName}</Text>. Paste a new personal
      access token, e.g. once the current one expires: it replaces the one in
      your Keychain only once Notion accepts it. To use another Notion account,
      paste one of its tokens.
    </Text>
  {:else}
    <Text level="muted">
      For this workspace only, with a personal access token of yours: todai sees
      what you see in that Notion workspace, and only ever reads it. The token
      is kept in your macOS Keychain, never in the workspace or its backups.
    </Text>
    <Card padding="md">
      <Text level="strong" weight="medium">
        In Notion's
        <Link
          href={DEVELOPER_PORTAL_URL}
          onclick={(event) => {
            event.preventDefault();
            openLink(DEVELOPER_PORTAL_URL);
          }}>Developer portal</Link
        >, under Personal access tokens, select New token:
      </Text>
      <Steps
        items={[
          nameStep,
          capabilityStep,
          "Workspace: the one this workspace's links point to",
          "Expiration: as you like. When Notion stops accepting it, todai tells you here",
          "Create it, then copy it: Notion shows it only once",
        ]}
      />
      <Text size="small" level="muted">
        No Personal access tokens section? On Free and Business plans only
        owners can create them, unless an owner allows members in Settings ›
        Connections. Guests can't.
      </Text>
    </Card>
  {/if}

  <Form id={formId} gap="sm" {onSubmit}>
    <FieldSecret
      label="Personal access token"
      placeholder="Paste the token Notion showed you"
      hint={refusal
        ? undefined
        : "todai asks Notion who it belongs to before keeping it."}
      error={refused
        ? "Notion refused this token: it may be cut short, expired or revoked. Copy it again, or create a new one."
        : undefined}
      aria-describedby={refusal && !refused ? warningId : undefined}
      bind:value={token}
      bind:revealed
      bind:ref={input}
    />
    <!-- Not an error of the token itself, which couldn't be checked -->
    {#if refusal && !refused}
      <InlineMessage id={warningId} tone="warning" variant="plain" role="alert">
        {#if refusal.kind === "offline"}
          Notion could not be reached, so the token wasn't checked nor kept: try
          again once online.
        {:else}
          Notion couldn't vouch for the token, so it wasn't kept: {refusal.kind ===
          "failed"
            ? refusal.message
            : `${refusal.kind.replace(/_/g, " ")}.`}
        {/if}
      </InlineMessage>
    {/if}
  </Form>

  {#if connect.isError}
    <ErrorBanner
      title="Could not keep the token"
      error={connect.error}
      onDismiss={() => connect.reset()}
    />
  {/if}
  {#snippet actions()}
    <Button variant="ghost" onclick={() => (show = false)}>Cancel</Button>
    <Button type="submit" form={formId} disabled={!canSubmit}>
      {#if connect.isPending}
        Checking with Notion…
      {:else if refusal}
        Try again
      {:else if replacing}
        Replace token
      {:else}
        Connect
      {/if}
    </Button>
  {/snippet}
</Modal>
