<script lang="ts">
import type { RecapTicket } from "../model/types";
import { plural } from "../model/words";

/** The tickets of a card that aren't done: the first ones in progress, then all of them once asked for. */
type CardTicketsProps = {
  tickets: readonly RecapTicket[];
};
const { tickets }: CardTicketsProps = $props();

const FIRST = 2;

let open = $state(false);
const inProgress = $derived(
  tickets.filter(({ status }) => status === "inProgress"),
);
const all = $derived([
  ...inProgress,
  ...tickets.filter(({ status }) => status === "toDo"),
]);
const first = $derived(inProgress.slice(0, FIRST));
const shown = $derived(open ? all : first);
const hidden = $derived(all.length - first.length);
</script>

{#if all.length > 0}
  <div class="tickets">
    {#if shown.length > 0}
      <ul>
        {#each shown as { id, title, status } (id)}
          <li class={["ticket", status]} {title}>
            <span class="line">{title || "Untitled"}</span>
          </li>
        {/each}
      </ul>
    {/if}
    {#if hidden > 0}
      <button
        type="button"
        class="more"
        aria-expanded={open}
        onclick={() => (open = !open)}
      >
        {#if open}
          Show less
        {:else if first.length > 0}
          {hidden} more
        {:else}
          Show {plural(hidden, "ticket")}
        {/if}
      </button>
    {/if}
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .tickets {
    @apply flex flex-col items-start border-t border-white/8 pt-2;

    ul {
      @apply flex w-full flex-col;
    }
  }

  .ticket {
    @apply flex min-w-0 items-center gap-2 py-0.5 text-[13px]/5 text-slate-300;
    @apply before:size-1.5 before:shrink-0 before:rounded-full before:bg-slate-500;

    &.inProgress {
      @apply before:bg-sky-400;
    }
  }

  .line {
    @apply min-w-0 truncate;
  }

  /* Above what picks the card */
  .more {
    @apply relative -ml-1 cursor-pointer rounded-md px-1 py-0.5 text-xs/5 text-slate-400 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  ul + .more {
    @apply ml-2.5;
  }
</style>
