<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import Surface from "#shared/ui/atoms/Surface.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import StatusLine from "#shared/ui/molecules/StatusLine.svelte";
import { goto } from "$app/navigation";
import type { NotionProblem } from "../model/notionProblems";

/** Tells which Notion database a list comes from, and whether it's up to date with it: or why it can't be. */
type NotionStatusLineProps = {
  /** The database's. */
  title: string;
  /** Whether the workspace is connected to Notion: a teammate can have set its database otherwise. */
  isConnected: boolean;
  /** Why to connect it, e.g. "connect Notion to see where they stand". */
  connectHint: string;
  isRefreshing: boolean;
  problem: NotionProblem | null;
  checkedAt?: Date;
  /** What the user has to set again, if anything. */
  missing?: { text: string; fix: string } | null;
  onRefresh: () => void;
  /** To connect it, or to change the database or its columns. */
  onSetup: () => void;
};
const {
  title,
  isConnected,
  connectHint,
  isRefreshing,
  problem,
  checkedAt,
  missing,
  onRefresh,
  onSetup,
}: NotionStatusLineProps = $props();

const shownProblem = $derived(isConnected && !isRefreshing ? problem : null);
</script>

{#snippet database()}
  <span>
    <Text as="span" level="strong" weight="medium">{title || "Untitled"}</Text>
    in Notion
  </span>
{/snippet}

<Surface padding="sm" class="shrink-0">
  <StatusLine
    size="md"
    role="status"
    class="ml-1.5"
    items={[
      database,
      ...(isConnected ? [] : [connectHint]),
      ...(shownProblem
        ? [{ text: shownProblem.text, tone: "warning" as const }]
        : []),
    ]}
    updatedAt={isConnected ? checkedAt : undefined}
    updatedLabel={shownProblem ? "last checked" : "checked"}
    pendingLabel={isConnected && isRefreshing ? "checking…" : undefined}
  >
    {#snippet actions()}
      {#if !isConnected}
        <Button variant="secondary" size="sm" onclick={onSetup}>Connect</Button>
      {:else}
        {#if shownProblem?.fix === "integrations"}
          <Button
            variant="secondary"
            size="sm"
            onclick={() => goto("/settings/integrations")}
          >
            Open Integrations
          </Button>
        {:else}
          <Button
            variant="ghost"
            size="sm"
            icon={IconArrowPath}
            disabled={isRefreshing}
            onclick={onRefresh}
          >
            {shownProblem ? "Try again" : "Refresh"}
          </Button>
        {/if}
        <Button variant="ghost" size="sm" onclick={onSetup}>Set up</Button>
      {/if}
    {/snippet}
  </StatusLine>
</Surface>
{#if isConnected && missing}
  <InlineMessage
    tone="warning"
    role="alert"
    action={{ label: missing.fix, onClick: onSetup }}
    class="-mt-3 shrink-0"
  >
    {missing.text}
  </InlineMessage>
{/if}
