<script lang="ts">
import type { Day } from "#core/time";
import type { Tag } from "#domains/tags";
import Highlight from "#shared/ui/atoms/Highlight.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import { contextMenu } from "#shared/ui/behaviors/contextMenu.ts";
import IconPencilSquare from "#shared/ui/icons/IconPencilSquare.svelte";
import IconSun from "#shared/ui/icons/IconSun.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import TagLabel from "#shared/ui/molecules/TagLabel.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { type TextPart, textOf } from "#shared/utils/textParts.ts";
import {
  createMoveTicketMutation,
  createToggleTicketMutation,
} from "../api/mutations";
import LinksMarker from "../links/ui/LinksMarker.svelte";
import type { Ticket } from "../model/types";
import TicketCheckbox from "./TicketCheckbox.svelte";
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

let lineRef = $state<HTMLElement>();
let openedDropdownMenu = $state(false);

let showUpsertDialog = $state(false);
/** Whether the edit modal was opened to edit the description: its editor is then focused. */
let editingDescription = $state(false);
const openEditModal = (description: boolean) => {
  editingDescription = description;
  showUpsertDialog = true;
};
</script>

<!-- On one line: whitespace around the title would show -->
{#snippet title()}<span title={item.title}>{#if shownTitleParts}<Highlight parts={shownTitleParts} />{:else}{item.title}{/if}</span>{/snippet}

{#snippet leading()}
  <TicketCheckbox
    {item}
    label={`Completed: ${item.title}`}
    bind:completed
    onToggle={(completed) => toggleCompleted.mutate(completed)}
  />
{/snippet}

{#snippet marks()}
  {#if item.description}
    <TicketDescriptionMarker ticket={item} onEdit={() => openEditModal(true)} />
  {/if}
  {#if item.links.length > 0}
    <LinksMarker links={item.links} title={item.title} />
  {/if}
{/snippet}

{#snippet excerpt()}<Highlight parts={excerptParts ?? []} />{/snippet}

{#snippet tagList()}
  <Inline as="ul" role="list" aria-label="Tags">
    {#each itemTags as { id, name, color } (id)}
      <li class="flex">
        <TagLabel {name} {color} level={id === selectedTagId ? "strong" : "muted"} />
      </li>
    {/each}
  </Inline>
{/snippet}

<ListItem
  bind:ref={lineRef}
  data-ticket-id={item.id}
  size="sm"
  {title}
  {leading}
  marks={item.description || item.links.length > 0 ? marks : undefined}
  detail={excerptParts ? excerpt : undefined}
  trailing={itemTags.length > 0 ? tagList : undefined}
  onclick={titleOpens ? () => openEditModal(false) : undefined}
  struck={completed}
  color={highlightTag?.color}
  {@attach contextMenu(() => (openedDropdownMenu = true))}
>
  {#snippet actions()}
    <IconButton
      icon={IconPencilSquare}
      label="Edit"
      size="xs"
      onclick={() => openEditModal(false)}
    />
    {#if !completed && item.day !== today}
      <IconButton
        icon={IconSun}
        label="Move to today"
        size="xs"
        disabled={moveTicket.isPending}
        onclick={() => moveTicket.mutate(today)}
      />
    {/if}
  {/snippet}
</ListItem>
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
