<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Surface from "#shared/ui/atoms/Surface.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import List from "#shared/ui/organisms/List.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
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

<Text level="muted">
  First, find the database that has your chantiers: you pick the chantiers
  themselves next. todai only reads it: it never changes your chantiers in Notion.
</Text>
<SearchField
  bind:value={text}
  label="Title of the database, or the address of one of its chantiers"
  pending={!!found.data && searching}
/>
{#if found.isError}
  <ErrorBanner title="Could not search in Notion" error={found.error} />
{:else if !found.data}
  <LoadingState size="sm" label="Asking Notion for your databases…" />
{:else}
  {#if found.data.databases.length > 0}
    <Surface radius="lg" class="flex min-h-0 flex-1 flex-col overflow-hidden">
      <ScrollArea padding="xs" class="flex-1">
        <List
          items={found.data.databases}
          itemKey={({ dataSourceId }) => dataSourceId}
          label="Databases"
          aria-busy={searching}
        >
          {#snippet item(database)}
            <ListItem
              title={database.title || "Untitled"}
              onclick={() => onPicked(database)}
            />
          {/snippet}
        </List>
      </ScrollArea>
    </Surface>
  {/if}
  <Text size="small" level="muted" role="status">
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
  </Text>
{/if}
