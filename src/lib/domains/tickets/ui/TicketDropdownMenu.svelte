<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import {
  addDays,
  DatePickerModal,
  dateToTodaiDate,
  formatDay,
} from "#core/time";
import type { Tag } from "#domains/tags";
import { TagUpsertModal } from "#domains/tags";
import { createTeamMembers } from "#domains/team";
import IconArrowRight from "#shared/ui/icons/IconArrowRight.svelte";
import IconArrowTopRightOnSquare from "#shared/ui/icons/IconArrowTopRightOnSquare.svelte";
import IconBolt from "#shared/ui/icons/IconBolt.svelte";
import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
import IconClock from "#shared/ui/icons/IconClock.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import IconLink from "#shared/ui/icons/IconLink.svelte";
import IconPencilSquare from "#shared/ui/icons/IconPencilSquare.svelte";
import IconRectangleStack from "#shared/ui/icons/IconRectangleStack.svelte";
import IconSun from "#shared/ui/icons/IconSun.svelte";
import IconTag from "#shared/ui/icons/IconTag.svelte";
import IconTrash from "#shared/ui/icons/IconTrash.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import DropdownDivider from "#shared/ui/molecules/DropdownDivider.svelte";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
import DropdownSubmenu from "#shared/ui/organisms/DropdownSubmenu.svelte";
import {
  createDeleteTicketMutation,
  createMoveTicketMutation,
  createPlanTicketMutation,
  createReorderTicketMutation,
  createSetTicketEstimateMutation,
  createSetTicketUrgentMutation,
  createUpdateTicketMutation,
} from "../api/mutations";
import { ticketsQueryOptions } from "../api/queries";
import { createRemoveTicketLinkMutation } from "../links/api/mutations";
import { openLink } from "../links/api/openLink";
import AddLinkModal from "../links/ui/AddLinkModal.svelte";
import LinkKindIcon from "../links/ui/LinkKindIcon.svelte";
import {
  formatEstimates,
  TICKET_ESTIMATE_MINUTES_PRESETS,
  TICKET_ESTIMATE_POINTS_PRESET,
} from "../model/estimates";
import { reorderToEdge } from "../model/order";
import { scopeOf } from "../model/scopes";
import type { Ticket, TicketScope } from "../model/types";
import { createPlanningGroups } from "../state/planningGroups.svelte";
import { sortOf } from "../state/ticketSorting.svelte";
import {
  isSprintLocked,
  pageLinkOf,
  SPRINT_FROM_NOTION,
} from "../sync/model/synced";
import TicketAssigneeItems from "./TicketAssigneeItems.svelte";
import TicketLineItemTagToggle from "./TicketLineItemTagToggle.svelte";
import TicketPlanningItems from "./TicketPlanningItems.svelte";

type TicketDropdownMenuProps = {
  anchor?: HTMLElement;
  /** Bindable value. */
  open?: boolean;
  item: Ticket;
  tags: readonly Tag[];
  /** The view its line is in, to put it first or last there: left out where it can't be, i.e. in the calendar. */
  scope?: TicketScope;
  /** Opens its edit modal, which its line has: also opened otherwise, e.g. from its description. */
  onEdit: () => void;
};
let {
  anchor,
  open = $bindable(false),
  item,
  tags,
  scope,
  onEdit,
}: TicketDropdownMenuProps = $props();

let showTagCreationModal = $state(false);
let showAddLinkModal = $state(false);
let showDatePicker = $state(false);

/** Updated when opened, so that a menu opened after midnight offers the right days. */
let today = $state(dateToTodaiDate(new Date()));
$effect(() => {
  if (open) today = dateToTodaiDate(new Date());
});
const tomorrow = $derived(addDays(today, 1));
/** Today and the next few days, but its own. */
const moveTargets = $derived(
  [0, 1, 2, 3, 4]
    .map((count) => addDays(today, count))
    .filter((day) => day !== item.day),
);
// Leaves the list it's moved from: tells where it went, with an undo
const moveTicket = createMoveTicketMutation(() => item, { undoable: true });

// The view's whole list, whatever the panel filters. Only while open
const scopeTickets = createQuery(() => ({
  ...ticketsQueryOptions(scope ?? scopeOf(item)),
  enabled: open && !!scope,
}));
const toFirst = $derived(reorderToEdge(scopeTickets.data ?? [], item, "first"));
const toLast = $derived(reorderToEdge(scopeTickets.data ?? [], item, "last"));
const reorderTicket = createReorderTicketMutation(() => scope ?? scopeOf(item));
const setTicketUrgent = createSetTicketUrgentMutation(() => item);

const sprints = createPlanningGroups("sprint");
const chantiers = createPlanningGroups("chantier");
const setSprint = createPlanTicketMutation(
  () => item,
  "sprint",
  () => sprints.find(item.sprintId),
);
const setChantier = createPlanTicketMutation(
  () => item,
  "chantier",
  () => chantiers.find(item.chantierId),
);

// None in a local workspace
const members = createTeamMembers();
const assignTicket = createUpdateTicketMutation();

const setTicketEstimate = createSetTicketEstimateMutation(() => item);
const removeLink = createRemoveTicketLinkMutation();
/** Those that come from Notion are removed there. */
const removableLinks = $derived(item.links.filter((link) => !link.fromNotion));
const pageLink = $derived(pageLinkOf(item));

// Created during initialization, as it reads the query client from the context
const deleteTicket = createDeleteTicketMutation(() => item);
let confirmItemDeletion = $state(false);
$effect(() => {
  if (!open) confirmItemDeletion = false;
});
</script>

<Dropdown bind:open {anchor}>
  <DropdownMenu placement="bottom-end">
    <!-- Opens a modal: the menu must close first, see `keepOpen` -->
    <DropdownItem keepOpen={false} onclick={onEdit}>
      {#snippet icon()}
        <IconPencilSquare />
      {/snippet}
      Edit…
    </DropdownItem>
    {#if pageLink}
      {@const { url } = pageLink}
      <DropdownItem keepOpen={false} onclick={() => openLink(url)}>
        {#snippet icon()}
          <IconArrowTopRightOnSquare />
        {/snippet}
        Open in Notion
      </DropdownItem>
    {/if}
    <DropdownSubmenu label="Set priority" keepOpenOnClick={false}>
      {#snippet icon()}
        <IconBolt />
      {/snippet}
      <!-- Not in a view sorted otherwise, where it would change nothing -->
      {#if scope && sortOf(scope) === "manual"}
        <DropdownItem
          disabled={!toFirst || reorderTicket.isPending}
          onclick={() =>
            toFirst && reorderTicket.mutate({ ticket: item, ...toFirst })}
        >
          First
        </DropdownItem>
        <DropdownItem
          disabled={!toLast || reorderTicket.isPending}
          onclick={() =>
            toLast && reorderTicket.mutate({ ticket: item, ...toLast })}
        >
          Last
        </DropdownItem>
        <DropdownDivider />
      {/if}
      <DropdownItem
        checked={item.urgent}
        disabled={setTicketUrgent.isPending}
        onclick={() => setTicketUrgent.mutate(!item.urgent)}
      >
        Urgent?
      </DropdownItem>
    </DropdownSubmenu>
    <DropdownSubmenu label="Move to" keepOpenOnClick={false}>
      {#snippet icon()}
        <IconArrowRight />
      {/snippet}
      {#each moveTargets as day (day)}
        <DropdownItem
          disabled={moveTicket.isPending}
          onclick={() => moveTicket.mutate(day)}
        >
          {#snippet icon()}
            {#if day === today}
              <IconSun />
            {/if}
          {/snippet}
          {#if day === today}
            Today
          {:else if day === tomorrow}
            Tomorrow <span class="hint">{formatDay(day)}</span>
          {:else}
            {formatDay(day)}
          {/if}
        </DropdownItem>
      {/each}
      <DropdownDivider />
      <!-- Opens a modal: the menu must close first, see `keepOpen` -->
      <DropdownItem keepOpen={false} onclick={() => (showDatePicker = true)}>
        {#snippet icon()}
          <IconCalendar />
        {/snippet}
        Pick a date…
      </DropdownItem>
      {#if item.day}
        <DropdownItem
          disabled={moveTicket.isPending}
          onclick={() => moveTicket.mutate(null)}
        >
          {#snippet icon()}
            <IconXMark />
          {/snippet}
          Remove the day
        </DropdownItem>
      {/if}
    </DropdownSubmenu>
    <!-- Nothing to choose until there's one -->
    {#if isSprintLocked(item, sprints.find(item.sprintId)?.endDay, today)}
      <DropdownItem disabled>
        {#snippet icon()}
          <IconFlag />
        {/snippet}
        {SPRINT_FROM_NOTION}
      </DropdownItem>
    {:else if sprints.optionsFor(item.sprintId).length > 0}
      <DropdownSubmenu label="Sprint" keepOpenOnClick={false}>
        {#snippet icon()}
          <IconFlag />
        {/snippet}
        <TicketPlanningItems
          kind="sprint"
          groups={sprints}
          selected={item.sprintId}
          disabled={setSprint.isPending}
          onPick={(group) => setSprint.mutate(group)}
        />
      </DropdownSubmenu>
    {/if}
    <!-- A synced ticket follows its page -->
    {#if !item.notion && chantiers.optionsFor(item.chantierId).length > 0}
      <DropdownSubmenu label="Chantier" keepOpenOnClick={false}>
        {#snippet icon()}
          <IconRectangleStack />
        {/snippet}
        <TicketPlanningItems
          kind="chantier"
          groups={chantiers}
          selected={item.chantierId}
          disabled={setChantier.isPending}
          onPick={(group) => setChantier.mutate(group)}
        />
      </DropdownSubmenu>
    {/if}
    {#if members.all.length > 0}
      <DropdownSubmenu label="Assign to" keepOpenOnClick={false}>
        {#snippet icon()}
          <IconUsers />
        {/snippet}
        <TicketAssigneeItems
          {members}
          assignee={item.assignee}
          disabled={assignTicket.isPending}
          onPick={(assignee) =>
            assignTicket.mutate({ ticket: item, changes: { assignee } })}
        />
      </DropdownSubmenu>
    {/if}
    <!-- Unless its weight comes from Notion -->
    {#if !item.notion?.decides.estimate}
    {@const estimateLabel = item.estimate
      ? `Estimate (${formatEstimates([item.estimate])})`
      : "Estimate"}
    <DropdownSubmenu label={estimateLabel} keepOpenOnClick={false}>
      {#snippet icon()}
        <IconClock />
      {/snippet}
      <DropdownSubmenu label="Time">
        {#each TICKET_ESTIMATE_MINUTES_PRESETS as { value } (value)}
          <DropdownItem
            onclick={() =>
              setTicketEstimate.mutate({
                unit: "minutes",
                value,
              })}
          >
            {formatEstimates([{ unit: "minutes", value }])}
          </DropdownItem>
        {/each}
      </DropdownSubmenu>
      <DropdownSubmenu label="Story points">
        {#each TICKET_ESTIMATE_POINTS_PRESET as { value } (value)}
          <DropdownItem
            onclick={() =>
              setTicketEstimate.mutate({
                unit: "points",
                value,
              })}
          >
            {formatEstimates([{ unit: "points", value }])}
          </DropdownItem>
        {/each}
      </DropdownSubmenu>
      {#if item.estimate}
        <DropdownDivider />
        <DropdownItem onclick={() => setTicketEstimate.mutate(null)}>
          Clear
        </DropdownItem>
      {/if}
    </DropdownSubmenu>
    {/if}
    <DropdownSubmenu label="Toggle tags">
      {#snippet icon()}
        <IconTag />
      {/snippet}
      {#each tags as tag (tag.id)}
        <DropdownItem onclick={() => {}}>
          <TicketLineItemTagToggle
            ticketId={item.id}
            ticketTagsIds={item.tagIds}
            {tag}
          />
        </DropdownItem>
      {/each}
      <DropdownDivider />
      <!-- Opens a modal: the menu must close first, see `keepOpen` -->
      <DropdownItem
        keepOpen={false}
        onclick={() => (showTagCreationModal = true)}
      >
        + Add a new tag
      </DropdownItem>
    </DropdownSubmenu>
    <!-- Opens a modal: the menu must close first, see `keepOpen` -->
    <DropdownItem keepOpen={false} onclick={() => (showAddLinkModal = true)}>
      {#snippet icon()}
        <IconLink />
      {/snippet}
      Add a link…
    </DropdownItem>
    {#if removableLinks.length > 0}
      <DropdownSubmenu label="Remove a link" keepOpenOnClick={false}>
        {#snippet icon()}
          <IconXMark />
        {/snippet}
        {#each removableLinks as link (link.id)}
          <DropdownItem onclick={() => removeLink.mutate(link)}>
            {#snippet icon()}
              <LinkKindIcon kind={link.kind} />
            {/snippet}
            {link.label}
          </DropdownItem>
        {/each}
      </DropdownSubmenu>
    {/if}
    <DropdownDivider />
    <DropdownItem
      onclick={() => {
        if (confirmItemDeletion) deleteTicket.mutate();
        else confirmItemDeletion = true;
      }}
    >
      {#snippet icon()}
        <IconTrash class="text-red-400" />
      {/snippet}
      <span class="text-red-400">
        {#if confirmItemDeletion}
          Confirm
        {:else}
          Delete
        {/if}
      </span>
    </DropdownItem>
  </DropdownMenu>
</Dropdown>
<TagUpsertModal bind:show={showTagCreationModal} />
<AddLinkModal bind:show={showAddLinkModal} ticket={item} />
<!-- Only while shown: the calendar has a menu per ticket -->
{#if showDatePicker}
  <DatePickerModal
    bind:show={showDatePicker}
    day={item.day}
    label="Move to"
    onPick={(day) => {
      if (day !== item.day) moveTicket.mutate(day);
    }}
  />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  /* After the day's name, as the side panel's hint for Today */
  .hint {
    @apply ml-1.5 text-white/50;
  }
</style>
