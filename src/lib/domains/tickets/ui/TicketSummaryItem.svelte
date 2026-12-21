<script lang="ts">
import type { Day } from "#core/time";
import type { Tag } from "#domains/tags";
import Button from "#shared/ui/Button.svelte";
import { contextMenu } from "#shared/ui/contextMenu.ts";
import FieldCheckbox from "#shared/ui/FieldCheckbox.svelte";
import HighlightedText from "#shared/ui/HighlightedText.svelte";
import IconPencilSquare from "#shared/ui/icons/IconPencilSquare.svelte";
import IconSun from "#shared/ui/icons/IconSun.svelte";
import { type TextPart, textOf } from "#shared/utils/textParts.ts";
import {
  createMoveTicketMutation,
  createToggleTicketMutation,
} from "../api/mutations";
import LinksMarker from "../links/ui/LinksMarker.svelte";
import type { Ticket } from "../model/types";
import TicketDescriptionMarker from "./TicketDescriptionMarker.svelte";
import TicketDropdownMenu from "./TicketDropdownMenu.svelte";
import TicketUpsertModal from "./TicketUpsertModal.svelte";

/** Slimmed down `TicketLineItem`: completeness toggle, title and tags, edition on right click. */
type TicketSummaryItemProps = {
  item: Ticket;
  tags: readonly Tag[];
  /** Tickets with this tag are highlighted in its color. */
  selectedTagId?: Tag["id"] | null;
  /** Tickets left undone on another day can be moved to it. */
  today: Day;
  /** Its title with the parts matching a search highlighted: ignored once it's not its title anymore, e.g. renamed. */
  titleParts?: readonly TextPart[];
  /** Shown under its title, e.g. the part of its description matching a search. */
  excerptParts?: readonly TextPart[] | null;
  /** Whether clicking its title opens it: where it's listed out of its place, e.g. found by a search. */
  titleOpens?: boolean;
};
const {
  item,
  tags,
  selectedTagId = null,
  today,
  titleParts,
  excerptParts,
  titleOpens = false,
}: TicketSummaryItemProps = $props();

const shownTitleParts = $derived(
  titleParts && textOf(titleParts) === item.title ? titleParts : null,
);

// Resolved from the tags list, so they follow tag renames without refetching tickets
const itemTags = $derived(tags.filter((tag) => item.tagIds.includes(tag.id)));
const highlightTag = $derived(itemTags.find((tag) => tag.id === selectedTagId));

// Follows the server state, but is checked/unchecked right away on click.
let completed = $derived(item.completed);
const toggleCompleted = createToggleTicketMutation(() => item, {
  onError: () => (completed = item.completed),
});

const moveTicket = createMoveTicketMutation(() => item);

let lineRef = $state<HTMLLIElement>();
let openedDropdownMenu = $state(false);

let showUpsertDialog = $state(false);
/** Whether the edit modal was opened to edit the description: its editor is then focused. */
let editingDescription = $state(false);
const openEditModal = (description: boolean) => {
  editingDescription = description;
  showUpsertDialog = true;
};
</script>

{#snippet title()}{#if shownTitleParts}<HighlightedText parts={shownTitleParts} />{:else}{item.title}{/if}{/snippet}

<li
  bind:this={lineRef}
  class={["ticket", completed && "completed", highlightTag && "highlighted"]}
  style:--tag-color={highlightTag?.color}
  {@attach contextMenu(() => (openedDropdownMenu = true))}
>
  <FieldCheckbox
    label={`Completed: ${item.title}`}
    hideLabel
    bind:checked={completed}
    onchange={(event) => toggleCompleted.mutate(event.currentTarget.checked)}
  />
  <span class="content">
    <span class="title-group">
      <!-- On one line: whitespace around the title would show -->
      {#if titleOpens}
        <button type="button" class="title" title={item.title} onclick={() => openEditModal(false)}>{@render title()}</button>
      {:else}
        <span class="title" title={item.title}>{@render title()}</span>
      {/if}
      <!-- Right after the title, so that they stay in view when the actions replace the tags -->
      {#if item.description}
        <TicketDescriptionMarker ticket={item} onEdit={() => openEditModal(true)} />
      {/if}
      {#if item.links.length > 0}
        <LinksMarker links={item.links} title={item.title} />
      {/if}
    </span>
    {#if excerptParts}
      <span class="excerpt"><HighlightedText parts={excerptParts} /></span>
    {/if}
  </span>
  <div class="trailing">
    {#if itemTags.length > 0}
      <ul class="tags" aria-label="Tags">
        {#each itemTags as tag (tag.id)}
          <li class={["tag", tag.id === selectedTagId && "selected"]}>
            <span class="tag-color" style:background-color={tag.color}></span>
            {tag.name}
          </li>
        {/each}
      </ul>
    {/if}
    <div class="actions">
      <div class="edit-action-container" title="Edit">
        <Button
          style="plain"
          size="xs"
          aria-label="Edit"
          onclick={() => openEditModal(false)}
        >
          <IconPencilSquare class="text-white hover:text-gray-300" />
        </Button>
      </div>
      {#if !completed && item.day !== today}
        <div class="add-to-day-action-container" title="Move to today">
          <Button
            style="plain"
            size="xs"
            aria-label="Move to today"
            disabled={moveTicket.isPending}
            onclick={() => moveTicket.mutate(today)}
          >
            <IconSun class="text-white hover:text-gray-300" />
          </Button>
        </div>
      {/if}
    </div>
  </div>
</li>
<TicketDropdownMenu
  bind:open={openedDropdownMenu}
  anchor={lineRef}
  {item}
  {tags}
  onEdit={() => openEditModal(false)}
/>
<!-- Only while shown: the calendar has many tickets. Out of the line, whose right click opens the menu. -->
{#if showUpsertDialog}
  <TicketUpsertModal
    bind:show={showUpsertDialog}
    existing={item}
    focusDescription={editingDescription}
  />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .ticket {
    @apply flex min-w-0 items-center gap-2 rounded-md px-2 py-1 transition hover:bg-white/5;
  }

  /* Tags and actions share the end of the row, as wide as the widest: the tags stay flush right, and the title never
     runs under the actions */
  .trailing {
    @apply grid shrink-0 items-center justify-items-end;
  }

  .actions {
    @apply col-start-1 row-start-1 flex items-center gap-1 opacity-0 transition-opacity;
  }

  .edit-action-container,
  .add-to-day-action-container {
    @apply flex;
  }

  /* The tags give way to the actions, like the side panel's tag counts to their menu button */
  .ticket:hover,
  .ticket:has(:focus-visible) {
    .actions {
      @apply opacity-100;
    }
    .tags {
      @apply opacity-0;
    }
  }

  /* Tinted with the selected tag's color, with a thin accent on the leading edge */
  .highlighted {
    @apply bg-[color-mix(in_oklab,var(--tag-color)_12%,transparent)] shadow-[inset_2px_0_0_var(--tag-color)];
    @apply hover:bg-[color-mix(in_oklab,var(--tag-color)_20%,transparent)];
  }

  .content {
    @apply flex min-w-0 flex-1 flex-col;
  }

  .title-group {
    @apply flex min-w-0 items-center gap-1.5;
  }

  .excerpt {
    @apply truncate text-xs/5 text-slate-400;
  }

  /* Its checkbox, tags and actions stay in line with its title, above its excerpt */
  .ticket:has(.excerpt) {
    @apply items-start;
  }

  .title {
    @apply min-w-0 truncate text-sm text-white;
  }

  button.title {
    @apply cursor-pointer rounded-xs text-left hover:underline;
    @apply focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500;
  }

  .completed .title {
    @apply text-slate-500 line-through;
  }

  .tags {
    @apply col-start-1 row-start-1 flex items-center gap-2 transition-opacity;
  }

  .tag {
    @apply flex items-center gap-1 text-xs text-slate-400;
    &.selected {
      @apply text-white;
    }
  }

  .tag-color {
    @apply size-2 rounded-full;
  }
</style>
