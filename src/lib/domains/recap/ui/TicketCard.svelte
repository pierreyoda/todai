<script lang="ts">
import type { Chantier } from "#domains/planning";
import type { RecapTicket } from "../model/types";
import type { ChantierFocus } from "../state/chantierFocus.svelte";
import OpenPageButton from "./OpenPageButton.svelte";

/** A ticket, which opens it, with its chantier, which makes it stand out. */
type TicketCardProps = {
  ticket: RecapTicket;
  chantier: Chantier | null;
  focus: ChantierFocus;
  onOpen: (id: RecapTicket["id"]) => void;
};
const { ticket, chantier, focus, onOpen }: TicketCardProps = $props();

const isPinned = $derived(!!chantier && focus.pinned === chantier.id);
</script>

<!-- The pointer only shows more of what the button of the chantier does -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<article
  class={[
    "card",
    isPinned && "pinned",
    chantier?.isDismissed && "dismissed",
    focus.isFaded(chantier?.id ?? null) && "faded",
  ]}
  style:--color={chantier?.color}
  onpointerenter={() => chantier && focus.hover(chantier.id)}
  onpointerleave={() => focus.hover(null)}
>
  <div class="top">
    <button
      type="button"
      class="title"
      title={ticket.title}
      onclick={() => onOpen(ticket.id)}
    >
      {ticket.title || "Untitled"}
    </button>
    <OpenPageButton {ticket} class="open-page" />
  </div>
  {#if chantier}
    <button
      type="button"
      class="chantier"
      title={chantier.name}
      aria-pressed={isPinned}
      onclick={() => focus.toggle(chantier.id)}
    >
      <span class="color"></span>
      <span class="truncate">{chantier.name}</span>
    </button>
  {:else}
    <span class="none">No chantier</span>
  {/if}
</article>

<style lang="postcss">
  @reference "tailwindcss";

  .card {
    @apply relative flex flex-col items-start gap-1 rounded-lg bg-slate-800 px-3 py-2 ring-1 ring-white/10 ring-inset;
    @apply transition-[opacity,background-color,box-shadow] duration-150 motion-reduce:transition-none;

    &:hover {
      @apply ring-white/20;
    }

    &.dismissed {
      @apply bg-slate-800/40 ring-white/6;
    }

    &.pinned {
      box-shadow: inset 0 0 0 1px --alpha(var(--color) / 70%);
      background: color-mix(in oklab, var(--color-slate-800), var(--color) 10%);
    }

    &.faded {
      @apply opacity-30;
    }
  }

  .top {
    @apply flex w-full min-w-0 items-start gap-1;
  }

  .title {
    @apply line-clamp-2 min-w-0 flex-1 cursor-pointer text-left text-[13px]/5 font-medium wrap-break-word text-slate-200 outline-hidden;
    /* The whole card opens it */
    @apply after:absolute after:inset-0 after:rounded-lg;
    @apply focus-visible:after:outline-2 focus-visible:after:outline-blue-500;
  }

  .top > :global(.open-page) {
    @apply relative -mr-1 opacity-0 focus-visible:opacity-100;
  }

  .card:hover :global(.open-page) {
    @apply opacity-100;
  }

  /* Above what opens the ticket */
  .chantier {
    @apply relative -mx-1 flex max-w-full min-w-0 cursor-pointer items-center gap-1.5 rounded-md px-1 text-left text-xs/5 text-slate-400 hover:bg-white/8 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .color {
    @apply size-2 shrink-0 rounded-xs bg-(--color);
  }

  .none {
    @apply text-xs/5 text-slate-500;
  }

  .dismissed {
    .title {
      @apply text-slate-400;
    }

    .color {
      @apply opacity-60;
    }
  }
</style>
