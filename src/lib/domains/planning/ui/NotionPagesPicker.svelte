<script lang="ts">
import { SvelteSet } from "svelte/reactivity";
import { notionHue } from "#core/integrations";
import Button from "#shared/ui/atoms/Button.svelte";
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import Dot from "#shared/ui/atoms/Dot.svelte";
import Surface from "#shared/ui/atoms/Surface.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ButtonGroup from "#shared/ui/molecules/ButtonGroup.svelte";
import Chip from "#shared/ui/molecules/Chip.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import EmptyState from "#shared/ui/organisms/EmptyState.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { createImportChantiersMutation } from "../api/mutations";
import {
  countChantiers,
  firstFilters,
  keptFilters,
  leadsOf,
  matchesFilters,
  NO_LEAD,
  searchPages,
  typesOf,
} from "../model/notionImport";
import { pageDetails } from "../model/notionPages";
import type {
  ChantierFilters,
  ImportablePage,
  NotionChantiers,
  NotionDatabaseSetup,
  NotionOption,
} from "../model/notionTypes";

/** Picks the pages to import, once read. Starts from the filters of the last import: they're set once. */
type NotionPagesPickerProps = {
  setup: NotionDatabaseSetup;
  found: NotionChantiers;
  statuses: readonly NotionOption[];
  /** The ID of the user in Notion. */
  userId: string;
  /** The name of the workspace's team, if it has one. */
  team?: string;
  /** Only these ones at first. */
  pageIds?: readonly string[];
  onClose: () => void;
};
const {
  setup,
  found,
  statuses,
  userId,
  team,
  pageIds,
  onClose,
}: NotionPagesPickerProps = $props();

const uid = $props.id();
const pickId = (pageId: string) => `${uid}-${pageId}`;

const database = $derived(setup.database);
/** Until the user asks for all of them. */
// svelte-ignore state_referenced_locally: changed here
let only = $state(pageIds);
const pages = $derived(
  only
    ? found.pages.filter(({ page }) => only?.includes(page.pageId))
    : found.pages,
);

let text = $state("");
// svelte-ignore state_referenced_locally: changed here
let filters = $state<ChantierFilters>(
  setup.filters
    ? keptFilters(setup.filters, database, statuses, found.pages, userId)
    : firstFilters(database, statuses, userId),
);
// svelte-ignore state_referenced_locally: the same
let suggests = $state(setup.suggests);
const shown = $derived(searchPages(pages, filters, text));
const shownPages = $derived([...shown.matching, ...shown.others]);

/** The IDs of the pages to import. */
const picked = new SvelteSet<string>();
/** Those that get a new chantier though one has the same name. */
const separate = new SvelteSet<string>();
const hidden = $derived(
  picked.size - shownPages.filter(({ page }) => picked.has(page.pageId)).length,
);

const typeOptions = $derived([
  { value: null, label: "Any type" },
  ...typesOf(pages).map(({ id, name }) => ({ value: id, label: name })),
]);
const leadOptions = $derived([
  { value: null, label: "Led by anyone" },
  { value: userId, label: "Led by me" },
  { value: NO_LEAD, label: "Without a lead" },
  ...leadsOf(
    pages.map(({ page }) => page),
    userId,
  ).map(({ id, name }) => ({ value: id, label: name })),
]);
/** With those that have no status, if any. */
const statusChips = $derived([
  ...statuses.map(({ id, name, color }) => ({ id, name, color })),
  ...(pages.some(({ page }) => !page.status)
    ? [{ id: null, name: "No status", color: "default" as const }]
    : []),
]);

const toggle = (set: SvelteSet<string>, id: string) => {
  if (!set.delete(id)) set.add(id);
};
const toggleStatus = (id: string | null) => {
  const { statusIds } = filters;
  filters.statusIds = statusIds.includes(id)
    ? statusIds.filter((other) => other !== id)
    : [...statusIds, id];
};
const clearFilters = () => {
  text = "";
  filters = { statusIds: [], typeId: null, leadId: null };
};

const importing = createImportChantiersMutation({
  onSuccess: (count) => {
    toasts.show(`Imported ${countChantiers(count)} from Notion`);
    onClose();
  },
});
const submit = () => {
  if (picked.size === 0 || importing.isPending) return;
  importing.mutate({
    dataSourceId: database.dataSourceId,
    picked: pages
      .filter(({ page }) => picked.has(page.pageId))
      .map(({ page, sameName }) => ({
        page,
        linkTo: separate.has(page.pageId) ? null : (sameName?.id ?? null),
      })),
    // Whatever the text: it's to find one, and isn't kept
    seen: pages
      .filter(({ page }) => matchesFilters(page, filters))
      .map(({ page }) => page.pageId),
    filters: $state.snapshot(filters),
    suggests,
  });
};
</script>

{#snippet row({ page, isImported, sameName, matchingTickets }: ImportablePage)}
  {@const details = isImported ? "Already in todai" : pageDetails(page)}
  <ListItem
    for={pickId(page.pageId)}
    disabled={isImported}
    title={page.title || "Untitled"}
    detail={sameName ? linking : details}
    truncate={!sameName}
  >
    {#snippet leading()}
      <Checkbox
        id={pickId(page.pageId)}
        checked={isImported || picked.has(page.pageId)}
        disabled={isImported}
        onchange={() => toggle(picked, page.pageId)}
      />
    {/snippet}
    {#snippet trailing()}
      <Inline gap="md">
        {#if matchingTickets > 0}
          <span>{matchingTickets} of your tickets</span>
        {/if}
        {#if page.status}
          <Inline as="span" gap="xs" class="max-w-48">
            <Dot hue={notionHue(page.status.color)} class="mr-0.5" />
            <Text as="span" size="small" truncate>{page.status.name}</Text>
          </Inline>
        {/if}
      </Inline>
    {/snippet}
  </ListItem>
  {#snippet linking()}
    {@const isSeparate = separate.has(page.pageId)}
    {details}
    <Inline gap="xs" wrap>
      <Text as="span" size="small" tone="info">
        {isSeparate
          ? "Creates a second chantier with this name."
          : `${sameName?.name} is already in todai: it gets linked, and keeps its tickets and its notes.`}
      </Text>
      <Button
        variant="ghost"
        size="xs"
        onclick={() => toggle(separate, page.pageId)}
      >
        {isSeparate ? "Link it instead" : "Create a new one"}
      </Button>
    </Inline>
  {/snippet}
{/snippet}

{#if only}
  <Inline gap="xs" class="shrink-0">
    <Text level="muted">New in Notion since your last import.</Text>
    <Button variant="ghost" size="xs" onclick={() => (only = undefined)}>
      Show all {countChantiers(found.pages.length)}
    </Button>
  </Inline>
{/if}
<Stack gap="md" class="shrink-0">
  <Inline>
    <SearchField
      bind:value={text}
      label="Search {countChantiers(pages.length)}"
      class="flex-1"
    />
    {#if database.leadColumn}
      <FieldSelect
        label="Lead"
        hideLabel
        class="w-44"
        options={leadOptions}
        bind:value={filters.leadId}
      />
    {/if}
    {#if database.typeColumn}
      <FieldSelect
        label="Type"
        hideLabel
        class="w-44"
        options={typeOptions}
        bind:value={filters.typeId}
      />
    {/if}
  </Inline>
  <Inline wrap role="group" aria-label={database.statusColumn.name}>
    {#each statusChips as status (status.id)}
      {@const isPicked = filters.statusIds.includes(status.id)}
      <Chip
        label={status.name}
        size="sm"
        selected={isPicked}
        muted={!isPicked}
        aria-pressed={isPicked}
        onclick={() => toggleStatus(status.id)}
      >
        {#snippet leading()}
          <Dot hue={notionHue(status.color)} />
        {/snippet}
      </Chip>
    {/each}
  </Inline>
</Stack>

<Surface radius="lg" class="flex min-h-0 flex-1 flex-col overflow-hidden">
  {#if shownPages.length > 0}
    <ScrollArea class="flex-1">
      <List label="Chantiers in Notion" divided>
        {#each shown.matching as found (found.page.pageId)}
          {@render row(found)}
        {/each}
        {#if shown.others.length > 0}
          <li>
            <Text size="small" level="muted" weight="medium" class="mx-3 my-1.5">
              {shown.others.length === 1 ? "1 other" : `${shown.others.length} others`},
              outside your filters
            </Text>
          </li>
          {#each shown.others as found (found.page.pageId)}
            {@render row(found)}
          {/each}
        {/if}
      </List>
    </ScrollArea>
  {:else}
    <EmptyState
      size="sm"
      class="flex-1"
      title={pages.length === 0
        ? "This database has no pages."
        : text.trim()
          ? "No chantier has this title, whatever the filters."
          : "No chantier matches these filters."}
      actions={pages.length > 0 ? showAll : undefined}
    />
  {/if}
</Surface>
{#snippet showAll()}
  <Button variant="secondary" size="sm" onclick={clearFilters}>
    Show all {pages.length}
  </Button>
{/snippet}

{#if !found.isComplete}
  <InlineMessage tone="warning" variant="plain" class="shrink-0">
    Notion didn't give all the chantiers of this database: some are missing here.
  </InlineMessage>
{/if}
{#if team}
  <Text size="small" level="muted" class="shrink-0">
    The names of the chantiers you import go to the folder of {team} with your
    next push.
  </Text>
{/if}
{#if importing.isError}
  <ErrorBanner
    title="Nothing was imported"
    error={importing.error}
    onDismiss={() => importing.reset()}
  />
{/if}
<ButtonGroup align="end" class="shrink-0">
  <FieldCheckbox
    class="mr-auto"
    label="Tell me when new chantiers match these filters"
    bind:checked={suggests}
  />
  {#if hidden > 0}
    <Text as="span" size="small" level="muted" tabular>{hidden} not shown</Text>
  {/if}
  <Button variant="ghost" onclick={onClose}>Cancel</Button>
  <Button
    disabled={picked.size === 0}
    pending={importing.isPending}
    onclick={submit}
  >
    {picked.size > 0
      ? `Import ${countChantiers(picked.size)}`
      : "Pick at least one"}
  </Button>
</ButtonGroup>
