<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import { notionDatabasesQueryOptions } from "../api/queries";
import type { FoundDatabase } from "../model/notionTypes";

/** Finds a Notion database, by its title, its address, or that of one of its pages. */
type NotionDatabasePickerProps = {
  onPicked: (database: FoundDatabase) => void;
};
const { onPicked }: NotionDatabasePickerProps = $props();

/** How long typing must stop before asking Notion, in milliseconds. */
const TYPING_DELAY = 300;

let text = $state("");
/** `text`, once typing stopped. */
let asked = $state("");
$effect(() => {
  const next = text.trim();
  const timer = setTimeout(() => (asked = next), TYPING_DELAY);
  return () => clearTimeout(timer);
});

const found = createQuery(() => notionDatabasesQueryOptions(asked));
/** Rather than a title. */
const isAddress = $derived(/^https?:|notion\.(so|com|site)\//i.test(asked));
const searching = $derived(found.isFetching || text.trim() !== asked);
</script>

<p class="intro">
  First, find the database that has your chantiers: you pick the chantiers
  themselves next. todai only reads it: it never changes your chantiers in Notion.
</p>
<SearchField
  bind:value={text}
  label="Title of the database, or the address of one of its chantiers"
/>
{#if found.isError}
  <ErrorBanner title="Could not search in Notion" error={found.error} />
{:else if !found.data}
  <p class="hint" role="status">Asking Notion for your databases…</p>
{:else}
  <ul class={["databases", searching && "searching"]} aria-busy={searching}>
    {#each found.data.databases as database (database.dataSourceId)}
      <li>
        <button
          type="button"
          class="database"
          onclick={() => onPicked(database)}
        >
          {database.title || "Untitled"}
        </button>
      </li>
    {/each}
  </ul>
  <p class="hint" role="status">
    {#if searching}
      Asking Notion…
    {:else if found.data.databases.length === 0}
      {#if isAddress}
        There's no database at this address that your token can read, nor one
        that has this page.
      {:else}
        No database has this title. To find it from one of your chantiers, paste
        the address of this chantier in Notion.
      {/if}
    {:else if !found.data.isComplete}
      Only the last edited ones are listed: type a part of the title to find
      others.
    {/if}
  </p>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .intro {
    @apply text-sm/6 text-slate-400;
  }

  .hint {
    @apply text-[13px]/5 text-slate-400;
  }

  .databases {
    @apply flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto rounded-lg p-1 ring-1 ring-white/10 transition-opacity;

    &.searching {
      @apply opacity-60;
    }
    &:empty {
      @apply hidden;
    }
  }

  .database {
    @apply w-full cursor-pointer truncate rounded-md px-3 py-1.5 text-left text-sm/6 text-white transition-colors hover:bg-white/8;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-500;
  }
</style>
