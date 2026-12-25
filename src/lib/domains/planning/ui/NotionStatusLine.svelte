<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import { formatRelativeTime } from "#shared/utils/timestamps.ts";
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
</script>

<div class="line">
  <p class="min-w-0 flex-1 py-1">
    <span class="font-medium text-white">{title || "Untitled"}</span>
    in Notion
    <span role="status">
      {#if !isConnected}
        · {connectHint}
      {:else if isRefreshing}
        · checking…
      {:else if problem}
        ·
        <span class="text-amber-300">{problem.text}</span>
        {#if checkedAt}
          · last checked {formatRelativeTime(checkedAt).toLowerCase()}
        {/if}
      {:else if checkedAt}
        · checked {formatRelativeTime(checkedAt).toLowerCase()}
      {/if}
    </span>
  </p>
  {#if !isConnected}
    <Button variant="secondary" size="sm" onclick={onSetup}>Connect</Button>
  {:else}
    {#if problem?.fix === "integrations" && !isRefreshing}
      <Button variant="secondary" size="sm" onclick={() => goto("/settings/integrations")}>
        Open Integrations
      </Button>
    {:else}
      <Button variant="ghost" size="sm" disabled={isRefreshing} onclick={onRefresh}>
        <IconArrowPath class={["self-center", isRefreshing && "animate-spin"]} />
        {problem && !isRefreshing ? "Try again" : "Refresh"}
      </Button>
    {/if}
    <Button variant="ghost" size="sm" onclick={onSetup}>Set up</Button>
  {/if}
</div>
{#if isConnected && missing}
  <div class="line missing" role="alert">
    <p class="min-w-0 flex-1 py-1">{missing.text}</p>
    <Button variant="secondary" size="sm" onclick={onSetup}>{missing.fix}</Button>
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .line {
    @apply flex shrink-0 items-center gap-1 rounded-lg bg-white/3 py-1.5 pr-1.5 pl-3.5 text-sm text-slate-400 ring-1 ring-white/10;
  }

  .missing {
    @apply -mt-3 text-amber-300;
  }
</style>
