<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import IconSpinner from "#shared/ui/icons/IconSpinner.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import { notionChantiersQueryOptions } from "../api/queries";
import { eitherOf } from "../model/notionImport";
import type { NotionDatabaseSetup } from "../model/notionTypes";
import NotionPagesPicker from "./NotionPagesPicker.svelte";

/** Reads the pages of the workspace's Notion database, then lets the user pick those to import. */
type NotionPagesProps = {
  setup: NotionDatabaseSetup;
  /** The ID of the user in Notion. */
  userId: string;
  /** The name of the workspace's team, if it has one. */
  team?: string;
  /** Only these ones, for the user to see all of them if they like. */
  pageIds?: readonly string[];
  /** To change the database, or its columns. */
  onChange: () => void;
  onClose: () => void;
};
const { setup, userId, team, pageIds, onChange, onClose }: NotionPagesProps =
  $props();

const database = $derived(setup.database);
/** How many pages were read so far. */
let read = $state(0);
const pages = createQuery(() =>
  notionChantiersQueryOptions(database.dataSourceId, (count) => (read = count)),
);
</script>

<div class="database">
  <p class="min-w-0 flex-1 truncate">
    <span class="font-medium text-white">{database.title || "Untitled"}</span>
    <span class="text-slate-400">
      · finished when {database.statusColumn.name} is
      {eitherOf(database.finishedOptions)}
    </span>
  </p>
  <Button variant="secondary" size="sm" onclick={onChange}>Change…</Button>
</div>
{#if pages.data?.statuses && !pages.isFetching}
  <NotionPagesPicker
    {setup}
    found={pages.data}
    statuses={pages.data.statuses}
    {userId}
    {team}
    {pageIds}
    {onClose}
  />
{:else}
  <div class="waiting">
    {#if pages.isFetching}
      <IconSpinner class="size-5 animate-spin" />
      <p role="status">
        {read > 0
          ? `${read} chantiers read from Notion…`
          : "Reading your chantiers from Notion…"}
      </p>
    {:else if pages.isError}
      <ErrorBanner
        title="Could not read the chantiers from Notion"
        error={pages.error}
      />
      <Button variant="secondary" onclick={() => pages.refetch()}>Try again</Button>
    {:else}
      <p role="alert">
        The column {database.statusColumn.name} isn't in this database anymore.
      </p>
      <Button onclick={onChange}>Pick another column</Button>
    {/if}
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .database {
    @apply mb-4 flex shrink-0 items-center gap-3 rounded-lg bg-white/3 px-3 py-2 ring-1 ring-white/10;
  }

  .waiting {
    @apply m-auto flex max-w-md flex-col items-center gap-3 text-center text-slate-400;
  }
</style>
