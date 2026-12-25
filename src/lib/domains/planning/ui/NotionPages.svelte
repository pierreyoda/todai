<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import { errorMessage } from "#shared/utils/errors.ts";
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

<ListItem
  as="div"
  variant="card"
  title={database.title || "Untitled"}
  detail={`finished when ${database.statusColumn.name} is ${eitherOf(database.finishedOptions)}`}
  inline
>
  {#snippet trailing()}
    <Button variant="secondary" size="sm" onclick={onChange}>Change…</Button>
  {/snippet}
</ListItem>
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
{:else if pages.isFetching}
  <LoadingState
    label={read > 0
      ? `${read} chantiers read from Notion…`
      : "Reading your chantiers from Notion…"}
  />
{:else if pages.isError}
  <ErrorState
    title="Could not read the chantiers from Notion"
    detail={errorMessage(pages.error)}
    onRetry={() => pages.refetch()}
  />
{:else}
  <InlineMessage
    tone="warning"
    role="alert"
    action={{ label: "Pick another column", onClick: onChange }}
  >
    The column {database.statusColumn.name} isn't in this database anymore.
  </InlineMessage>
{/if}
