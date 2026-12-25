<script lang="ts">
import type { Tag } from "#domains/tags";
import Button from "#shared/ui/atoms/Button.svelte";
import Dot from "#shared/ui/atoms/Dot.svelte";
import IconInbox from "#shared/ui/icons/IconInbox.svelte";
import IconMagnifyingGlass from "#shared/ui/icons/IconMagnifyingGlass.svelte";
import IconSun from "#shared/ui/icons/IconSun.svelte";
import IconTag from "#shared/ui/icons/IconTag.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import EmptyState from "#shared/ui/organisms/EmptyState.svelte";
import type { TicketScope } from "../model/types";

type TicketsEmptyStateProps = {
  /** The view having no tickets to show. */
  scope: TicketScope;
  /** Set when the view has tickets, but none with this tag. */
  filterTag?: Tag | null;
  onClearFilter?: () => void;
  /** Set when the view has tickets, but none of this member (among the ones with `filterTag`, if set): or of nobody. */
  filterAssignee?: { name: string | null } | null;
  onClearAssignee?: () => void;
  /** Set when the view has tickets, but none matching this query (among the ones that the filters keep). */
  searchQuery?: string | null;
  onClearSearch?: () => void;
  /** Set when the view has tickets, but none of the pressed people: what tells it. */
  filterPeople?: string | null;
  onClearPeople?: () => void;
};
const {
  scope,
  filterTag,
  onClearFilter,
  filterAssignee,
  onClearAssignee,
  searchQuery,
  onClearSearch,
  filterPeople,
  onClearPeople,
}: TicketsEmptyStateProps = $props();

/** By kind of view: where its tickets are, then what's told when it has none. */
const TEXTS: Record<
  TicketScope["kind"],
  { others: string; title: string; hint: string }
> = {
  day: {
    others: "are planned today",
    title: "A fresh, clear day",
    hint: "Nothing planned yet: add your first ticket above.",
  },
  backlog: {
    others: "are in the backlog",
    title: "The backlog is empty",
    hint: "Tickets without a day or a sprint wait here: add one above.",
  },
  sprint: {
    others: "are in this sprint",
    title: "Nothing in this sprint yet",
    hint: "Add its first ticket above.",
  },
  chantier: {
    others: "are in this chantier",
    title: "Nothing in this chantier yet",
    hint: "Add its first ticket above.",
  },
};
const texts = $derived(TEXTS[scope.kind]);

const icon = $derived.by(() => {
  if (searchQuery) return IconMagnifyingGlass;
  if (filterAssignee) return IconUsers;
  if (filterTag) return IconTag;
  if (filterPeople) return IconUsers;
  return scope.kind === "day" ? IconSun : IconInbox;
});

/** What's told, and how to see other tickets. */
const content = $derived.by(() => {
  if (searchQuery) {
    return {
      title: `No tickets match “${searchQuery}”`,
      hint: filterAssignee
        ? `Searched among the tickets assigned to ${filterAssignee.name ?? "nobody"}.`
        : filterTag
          ? amongTagged
          : `Other tickets ${texts.others}, just not matching this search.`,
      action: "Clear the search",
      onAction: onClearSearch,
    };
  }
  if (filterAssignee) {
    return {
      title: `No tickets assigned to ${filterAssignee.name ?? "nobody"}`,
      hint: filterTag
        ? amongTagged
        : `Other tickets ${texts.others}, just not with this assignee.`,
      action: "Show everyone's tickets",
      onAction: onClearAssignee,
    };
  }
  if (filterTag) {
    return {
      title: noneTagged,
      hint: `Other tickets ${texts.others}, just not with this tag.`,
      action: "Show all tickets",
      onAction: onClearFilter,
    };
  }
  if (filterPeople) {
    return {
      title: filterPeople,
      hint: `Other people's tickets ${texts.others}.`,
      action: "Show everyone's tickets",
      onAction: onClearPeople,
    };
  }
  return texts;
});
</script>

<!-- On one line: whitespace would show before the full stop -->
{#snippet tag()}<Dot color={filterTag?.color} class="mr-1" />{filterTag?.name}{/snippet}

{#snippet amongTagged()}Searched among the tickets tagged {@render tag()}.{/snippet}

{#snippet noneTagged()}No tickets tagged {@render tag()}{/snippet}

{#snippet actions()}
  {#if "onAction" in content}
    <Button variant="secondary" onclick={content.onAction}>
      {content.action}
    </Button>
  {/if}
{/snippet}

<EmptyState
  role="status"
  level={2}
  {icon}
  color={filterTag?.color}
  turning={icon === IconSun}
  title={content.title}
  hint={content.hint}
  actions={"onAction" in content && content.onAction ? actions : undefined}
  class="grow"
/>
