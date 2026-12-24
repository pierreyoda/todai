<script lang="ts">
import type { Snippet } from "svelte";
import { MemberAvatar } from "#domains/team";
import type { RecapColumn } from "../model/types";
import { plural } from "../model/words";
import StatusBar from "./StatusBar.svelte";

/** What someone has in the sprint: who they are and how far they are, then `children`. */
type RecapColumnProps = {
  column: RecapColumn;
  /** In how many chantiers they have tickets. */
  chantierCount: number;
  /** What to say rather than `children`, if there's nothing to show. */
  emptyText: string | null;
  children: Snippet;
};
const { column, chantierCount, emptyText, children }: RecapColumnProps =
  $props();

const id = $props.id();
const { person, counts, progress, tickets } = $derived(column);
const summary = $derived(
  [
    chantierCount > 0 && plural(chantierCount, "chantier"),
    counts.inProgress > 0
      ? `${counts.inProgress} in progress`
      : tickets.length > 0 && plural(tickets.length, "ticket"),
  ]
    .filter(Boolean)
    .join(" · "),
);
</script>

<section class="column" aria-labelledby={id}>
  <header class="head">
    <div class="who">
      {#if person}
        <MemberAvatar name={person.name} size="md" isMe={person.isMe} />
      {:else}
        <span class="nobody" aria-hidden="true"></span>
      {/if}
      <div class="min-w-0">
        <h2 {id} class="name" title={person?.name}>
          <span class="truncate">{person?.name ?? "Nobody"}</span>
          {#if person?.isMe}
            <span class="you">You</span>
          {/if}
        </h2>
        <p class="summary">{summary || "No tickets"}</p>
      </div>
    </div>
    <StatusBar {progress} />
  </header>
  <div class="body">
    {#if emptyText !== null}
      <p class="empty">{emptyText}</p>
    {:else}
      {@render children()}
    {/if}
  </div>
</section>

<style lang="postcss">
  @reference "tailwindcss";

  .column {
    @apply flex w-68 shrink-0 flex-col rounded-xl border border-white/8 bg-white/3;
  }

  /* Stays while the cards scroll under it: opaque, as the page with the column on it */
  .head {
    @apply sticky top-0 z-10 flex flex-col gap-2.5 rounded-t-[11px] border-b border-white/8 p-3;
    background: color-mix(in oklab, var(--color-slate-900), white 3%);
  }

  .who {
    @apply flex items-center gap-2.5;
  }

  .nobody {
    @apply size-7 shrink-0 rounded-full border border-dashed border-slate-500;
  }

  .name {
    @apply flex items-baseline gap-1.5 text-sm/5 font-semibold text-white;
  }

  .you {
    @apply shrink-0 text-xs font-medium text-slate-400;
  }

  .summary {
    @apply truncate text-xs/4 text-slate-400 tabular-nums;
  }

  .body {
    @apply flex flex-col gap-2 p-2;
  }

  .empty {
    @apply px-2 py-4 text-center text-[13px]/5 text-slate-500;
  }
</style>
