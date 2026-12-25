<script lang="ts">
import { cubicOut } from "svelte/easing";
import { fly } from "svelte/transition";

import type { Tag } from "#domains/tags";
import Button from "#shared/ui/atoms/Button.svelte";
import IconInbox from "#shared/ui/icons/IconInbox.svelte";
import IconMagnifyingGlass from "#shared/ui/icons/IconMagnifyingGlass.svelte";
import IconSun from "#shared/ui/icons/IconSun.svelte";
import IconTag from "#shared/ui/icons/IconTag.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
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
  /** Set when the view has tickets, but none of the user: they're the only ones shown. */
  onShowEveryone?: () => void;
};
const {
  scope,
  filterTag,
  onClearFilter,
  filterAssignee,
  onClearAssignee,
  searchQuery,
  onClearSearch,
  onShowEveryone,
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
</script>

<div
  class="empty-tickets"
  style:--accent={filterTag?.color}
  role="status"
  in:fly={{ y: 16, duration: 400, easing: cubicOut }}
>
  <div class="illustration" aria-hidden="true">
    <span class="ripple"></span>
    <span class="ripple delayed"></span>
    <div class="disc">
      {#if searchQuery}
        <IconMagnifyingGlass class="size-14" />
      {:else if filterAssignee}
        <IconUsers class="size-14" />
      {:else if filterTag}
        <IconTag class="size-14" />
      {:else if onShowEveryone}
        <IconUsers class="size-14" />
      {:else if scope.kind === "day"}
        <IconSun class="spin size-16" />
      {:else}
        <IconInbox class="size-14" />
      {/if}
    </div>
  </div>
  {#if searchQuery}
    <h2 class="title">No tickets match “{searchQuery}”</h2>
    {#if filterAssignee}
      <p class="hint">
        Searched among the tickets assigned to {filterAssignee.name ?? "nobody"}.
      </p>
    {:else if filterTag}
      <p class="hint">
        Searched among the tickets tagged <span class="text-(--accent)">{filterTag.name}</span>.
      </p>
    {:else}
      <p class="hint">Other tickets {texts.others}, just not matching this search.</p>
    {/if}
    {#if onClearSearch}
      <Button variant="secondary" class="mt-2" onclick={onClearSearch}>
        Clear the search
      </Button>
    {/if}
  {:else if filterAssignee}
    <h2 class="title">
      No tickets assigned to {filterAssignee.name ?? "nobody"}
    </h2>
    <p class="hint">
      {#if filterTag}
        Searched among the tickets tagged <span class="text-(--accent)">{filterTag.name}</span>.
      {:else}
        Other tickets {texts.others}, just not with this assignee.
      {/if}
    </p>
    {#if onClearAssignee}
      <Button variant="secondary" class="mt-2" onclick={onClearAssignee}>
        Show everyone's tickets
      </Button>
    {/if}
  {:else if filterTag}
    <h2 class="title">
      No tickets tagged <span class="text-(--accent)">{filterTag.name}</span>
    </h2>
    <p class="hint">Other tickets {texts.others}, just not with this tag.</p>
    {#if onClearFilter}
      <Button variant="secondary" class="mt-2" onclick={onClearFilter}>
        Show all tickets
      </Button>
    {/if}
  {:else if onShowEveryone}
    <h2 class="title">None of its tickets is yours</h2>
    <p class="hint">Other people's tickets {texts.others}.</p>
    <Button variant="secondary" class="mt-2" onclick={onShowEveryone}>
      Show everyone's tickets
    </Button>
  {:else}
    <h2 class="title">{texts.title}</h2>
    <p class="hint">{texts.hint}</p>
  {/if}
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .empty-tickets {
    /* Pink by default, the tag's color when filtering */
    --accent: var(--color-pink-400);
    @apply flex grow flex-col items-center justify-center gap-2 p-8 text-center;
  }

  .illustration {
    @apply relative mb-6 flex size-40 items-center justify-center;
  }

  /* Rings expanding outwards from the disc, staggered */
  .ripple {
    @apply absolute inset-6 rounded-full border border-(--accent) opacity-0;
    animation: ripple 4s ease-out infinite;
    @apply motion-reduce:hidden;
    &.delayed {
      animation-delay: 2s;
    }
  }

  .disc {
    @apply flex size-28 items-center justify-center rounded-full text-(--accent);
    @apply bg-[radial-gradient(circle,color-mix(in_oklab,var(--accent)_22%,transparent),transparent_70%)];
    @apply ring-1 ring-white/10 ring-inset;
    animation: glow 4s ease-in-out infinite;
    @apply motion-reduce:animate-none;
  }

  .disc :global(.spin) {
    animation: spin 24s linear infinite;
    @apply motion-reduce:animate-none;
  }

  .title {
    @apply text-xl font-semibold text-white;
  }

  .hint {
    @apply max-w-xs text-sm text-slate-400;
  }

  @keyframes ripple {
    0% {
      transform: scale(1);
      opacity: 0.6;
    }
    100% {
      transform: scale(1.5);
      opacity: 0;
    }
  }

  @keyframes glow {
    0%,
    100% {
      box-shadow: 0 0 24px -8px var(--accent);
    }
    50% {
      box-shadow: 0 0 48px -4px var(--accent);
    }
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
