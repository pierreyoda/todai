<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/Button.svelte";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import { formatRelativeTime } from "#shared/utils/timestamps.ts";
import { createRefreshChantiersMutation } from "../api/mutations";
import { chantiersRefreshQueryOptions } from "../api/queries";
import type { NotionDatabaseSetup } from "../model/notionTypes";

/** Tells which Notion database the chantiers come from, and keeps them up to date with it while it's shown. */
type NotionLineProps = {
  setup: NotionDatabaseSetup;
  /** Whether the workspace is connected to Notion. */
  isConnected: boolean;
  /** To change the database, or its columns. */
  onSetup: () => void;
};
const { setup, isConnected, onSetup }: NotionLineProps = $props();

const refresh = createQuery(() => chantiersRefreshQueryOptions);
const refreshNow = createRefreshChantiersMutation();
const isRefreshing = $derived(refresh.isFetching || refreshNow.isPending);
const checkedAt = $derived(setup.lastCheck?.checkedAt);
</script>

<div class="line">
  <p class="min-w-0 flex-1 truncate">
    <span class="font-medium text-white">
      {setup.database.title || "Untitled"}
    </span>
    in Notion
    <span role="status">
      {#if isConnected && isRefreshing}
        · checking…
      {:else if checkedAt}
        · checked {formatRelativeTime(checkedAt).toLowerCase()}
      {/if}
    </span>
  </p>
  {#if isConnected}
    <Button
      style="plain"
      size="sm"
      disabled={isRefreshing}
      onclick={() => refreshNow.mutate()}
    >
      <IconArrowPath class={["self-center", isRefreshing && "animate-spin"]} />
      Refresh
    </Button>
  {/if}
  <Button style="plain" size="sm" onclick={onSetup}>Set up</Button>
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .line {
    @apply flex shrink-0 items-center gap-1 rounded-lg bg-white/3 py-1.5 pr-1.5 pl-3.5 text-sm text-slate-400 ring-1 ring-white/10;
  }
</style>
