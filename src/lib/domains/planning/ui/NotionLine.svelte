<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/Button.svelte";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import { formatRelativeTime } from "#shared/utils/timestamps.ts";
import { goto } from "$app/navigation";
import { createRefreshChantiersMutation } from "../api/mutations";
import { chantiersRefreshQueryOptions } from "../api/queries";
import { describeChantiersProblem } from "../model/notionProblems";
import type { NotionDatabaseSetup } from "../model/notionTypes";

/**
 * Tells which Notion database the chantiers come from, and keeps them up to date with it while it's shown: or tells why
 * they can't be.
 */
type NotionLineProps = {
  setup: NotionDatabaseSetup;
  /** Whether the workspace is connected to Notion: a teammate can have set its database otherwise. */
  isConnected: boolean;
  /** To connect it, or to change the database or its columns. */
  onSetup: () => void;
};
const { setup, isConnected, onSetup }: NotionLineProps = $props();

const refresh = createQuery(() => chantiersRefreshQueryOptions);
const refreshNow = createRefreshChantiersMutation();
const isRefreshing = $derived(refresh.isFetching || refreshNow.isPending);
const checkedAt = $derived(setup.lastCheck?.checkedAt);
/** Of the last check, asked for or not: the former becomes the query's. */
const problem = $derived.by(() => {
  const error = refreshNow.error ?? refresh.error;
  if (error)
    return describeChantiersProblem({ kind: "failed", message: String(error) });
  const found = refresh.data?.problem;
  return found ? describeChantiersProblem(found) : null;
});
const isStatusMissing = $derived(
  !!setup.lastCheck && !setup.lastCheck.statuses,
);
</script>

<div class="line">
  <p class="min-w-0 flex-1 py-1">
    <span class="font-medium text-white">
      {setup.database.title || "Untitled"}
    </span>
    in Notion
    <span role="status">
      {#if !isConnected}
        · connect Notion to see where they stand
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
    <Button color="zinc" size="sm" onclick={onSetup}>Connect</Button>
  {:else}
    {#if problem?.fix === "integrations" && !isRefreshing}
      <Button color="zinc" size="sm" onclick={() => goto("/settings/integrations")}>
        Open Integrations
      </Button>
    {:else}
      <Button
        style="plain"
        size="sm"
        disabled={isRefreshing}
        onclick={() => refreshNow.mutate()}
      >
        <IconArrowPath class={["self-center", isRefreshing && "animate-spin"]} />
        {problem && !isRefreshing ? "Try again" : "Refresh"}
      </Button>
    {/if}
    <Button style="plain" size="sm" onclick={onSetup}>Set up</Button>
  {/if}
</div>
{#if isConnected && isStatusMissing}
  <div class="line missing" role="alert">
    <p class="min-w-0 flex-1 py-1">
      The column {setup.database.statusColumn.name} isn't in this database
      anymore: the chantiers keep their last status.
    </p>
    <Button color="zinc" size="sm" onclick={onSetup}>Select a column</Button>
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
