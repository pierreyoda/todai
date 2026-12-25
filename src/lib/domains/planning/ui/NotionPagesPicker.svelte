<script lang="ts">
import { SvelteSet } from "svelte/reactivity";
import { NotionColorDot } from "#core/integrations";
import Button from "#shared/ui/atoms/Button.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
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
  {@const details = pageDetails(page)}
  <li class={["page", isImported && "imported"]}>
    <label class="pick">
      <input
        type="checkbox"
        checked={isImported || picked.has(page.pageId)}
        disabled={isImported}
        onchange={() => toggle(picked, page.pageId)}
      />
      <span class="min-w-0 flex-1">
        <span class="title">{page.title || "Untitled"}</span>
        {#if isImported}
          <span class="details">Already in todai</span>
        {:else if details}
          <span class="details">{details}</span>
        {/if}
      </span>
      {#if matchingTickets > 0}
        <span class="shrink-0 text-xs/5 text-slate-300">
          {matchingTickets} of your tickets
        </span>
      {/if}
      {#if page.status}
        <span class="page-status">
          <NotionColorDot color={page.status.color} />
          {page.status.name}
        </span>
      {/if}
    </label>
    {#if sameName}
      <p class="same-name">
        {#if separate.has(page.pageId)}
          Creates a second chantier with this name.
        {:else}
          {sameName.name} is already in todai: it gets linked, and keeps its
          tickets and its notes.
        {/if}
        <button
          type="button"
          class="change"
          onclick={() => toggle(separate, page.pageId)}
        >
          {separate.has(page.pageId) ? "Link it instead" : "Create a new one"}
        </button>
      </p>
    {/if}
  </li>
{/snippet}

{#if only}
  <p class="only">
    New in Notion since your last import.
    <button type="button" class="change" onclick={() => (only = undefined)}>
      Show all {countChantiers(found.pages.length)}
    </button>
  </p>
{/if}
<div class="filters">
  <SearchField
    bind:value={text}
    label="Search {countChantiers(pages.length)}"
    class="flex-1"
  />
  {#if database.leadColumn}
    <FieldSelect
      label="Lead"
      hideLabel
      class="w-44!"
      options={leadOptions}
      bind:value={filters.leadId}
    />
  {/if}
  {#if database.typeColumn}
    <FieldSelect
      label="Type"
      hideLabel
      class="w-44!"
      options={typeOptions}
      bind:value={filters.typeId}
    />
  {/if}
</div>
<div class="statuses" role="group" aria-label={database.statusColumn.name}>
  {#each statusChips as status (status.id)}
    <button
      type="button"
      class="status"
      aria-pressed={filters.statusIds.includes(status.id)}
      onclick={() => toggleStatus(status.id)}
    >
      <NotionColorDot color={status.color} />
      {status.name}
    </button>
  {/each}
</div>

{#if shownPages.length > 0}
  <ul class="pages">
    {#each shown.matching as found (found.page.pageId)}
      {@render row(found)}
    {/each}
    {#if shown.others.length > 0}
      <li class="others">
        {shown.others.length === 1 ? "1 other" : `${shown.others.length} others`},
        outside your filters
      </li>
      {#each shown.others as found (found.page.pageId)}
        {@render row(found)}
      {/each}
    {/if}
  </ul>
{:else}
  <div class="empty">
    <p>
      {pages.length === 0
        ? "This database has no pages."
        : text.trim()
          ? "No chantier has this title, whatever the filters."
          : "No chantier matches these filters."}
    </p>
    {#if pages.length > 0}
      <Button variant="secondary" size="sm" onclick={clearFilters}>
        Show all {pages.length}
      </Button>
    {/if}
  </div>
{/if}

<div class="notes">
  {#if !found.isComplete}
    <p class="text-amber-300" role="status">
      Notion didn't give all the chantiers of this database: some are missing
      here.
    </p>
  {/if}
  {#if team}
    <p>
      The names of the chantiers you import go to the folder of {team} with your
      next push.
    </p>
  {/if}
</div>
{#if importing.isError}
  <ErrorBanner
    title="Nothing was imported"
    error={importing.error}
    onDismiss={() => importing.reset()}
  />
{/if}
<footer class="footer">
  <FieldCheckbox
    class="mr-auto"
    label="Tell me when new chantiers match these filters"
    color="pink"
    bind:checked={suggests}
  />
  {#if hidden > 0}
    <span class="text-[13px]/5 text-slate-400">{hidden} not shown</span>
  {/if}
  <Button variant="ghost" onclick={onClose}>Cancel</Button>
  <Button disabled={picked.size === 0 || importing.isPending} onclick={submit}>
    {importing.isPending
      ? "Importing…"
      : picked.size > 0
        ? `Import ${countChantiers(picked.size)}`
        : "Pick at least one"}
  </Button>
</footer>

<style lang="postcss">
  @reference "tailwindcss";

  .filters {
    @apply flex shrink-0 items-center gap-2;
  }

  .only {
    @apply mb-3 shrink-0 text-[13px]/5 text-slate-400;
  }

  .statuses {
    @apply my-3 flex shrink-0 flex-wrap gap-1.5;
  }

  .status {
    @apply inline-flex cursor-pointer items-center gap-1.5 rounded-full px-2.5 py-0.5 text-[13px]/5 text-slate-400 ring-1 ring-white/10 transition-colors hover:bg-white/5;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;

    &[aria-pressed="true"] {
      @apply bg-white/10 text-white ring-white/25;
    }
  }

  .pages {
    @apply min-h-0 flex-1 overflow-y-auto rounded-lg ring-1 ring-white/10;
  }

  .page {
    @apply border-b border-white/5 last:border-b-0;
  }

  .others {
    @apply border-b border-white/5 bg-white/3 px-3 py-1.5 text-xs/5 font-medium text-slate-400;
  }

  .pick {
    @apply flex cursor-pointer items-center gap-3 px-3 py-2 hover:bg-white/4;

    input {
      @apply size-4 shrink-0 accent-pink-500;
    }
  }

  .imported .pick {
    @apply cursor-default opacity-55 hover:bg-transparent;
  }

  .title {
    @apply block truncate text-sm/5 font-medium text-white;
  }

  .details {
    @apply block truncate text-xs/5 text-slate-400;
  }

  .page-status {
    @apply flex max-w-48 shrink-0 items-center gap-1.5 truncate text-xs/5 text-slate-300;
  }

  /* Under the title, after the checkbox */
  .same-name {
    @apply -mt-1 pr-3 pb-2 pl-10 text-xs/5 text-sky-300;
  }

  .change {
    @apply ml-1 cursor-pointer rounded-sm font-medium text-pink-400 underline underline-offset-2 hover:text-pink-300;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .empty {
    @apply flex min-h-0 flex-1 flex-col items-center justify-center gap-3 rounded-lg text-slate-400 ring-1 ring-white/10;
  }

  .notes {
    @apply flex shrink-0 flex-col gap-1 pt-3 text-[13px]/5 text-slate-400;
  }

  .footer {
    @apply flex shrink-0 items-center gap-3 pt-3;
  }
</style>
