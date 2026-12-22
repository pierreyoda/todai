<script lang="ts">
import Button from "#shared/ui/Button.svelte";
import { pickAll, togglePicked } from "../model/linked";
import { describeChanges } from "../model/messages";
import type { LinkedTicket, SyncScope } from "../model/types";

/** Picks which regular tickets become those of the pages that they link to, telling what this changes of each. */
type LinkedTicketsPickerProps = {
  linked: readonly LinkedTicket[];
  scope: SyncScope;
  /** Bindable: their IDs. */
  picked: readonly string[];
};
let {
  linked,
  scope,
  picked = $bindable(),
}: LinkedTicketsPickerProps = $props();

const all = $derived(pickAll(linked));
</script>

<section class="picker" aria-labelledby="linked-tickets-title">
  <div class="flex items-center gap-3">
    <h3 id="linked-tickets-title" class="title">
      {linked.length === 1
        ? "One of your tickets already links to one of them"
        : `${linked.length} of your tickets already link to some of them`}
    </h3>
    {#if linked.length > 1}
      <Button
        style="plain"
        size="xs"
        onclick={() => (picked = picked.length > 0 ? [] : all)}
      >
        {picked.length > 0 ? "Pick none" : "Pick all"}
      </Button>
    {/if}
  </div>
  <p class="hint">
    {#if scope.kind === "sprint"}
      Those you pick become the synced ones, in their sprint and chantier in
      Notion. They keep their day, description and tags.
    {:else}
      Those you pick become the synced ones, and keep their day, sprint,
      description and tags.
    {/if}
    The others don't change: a new ticket is created besides.
  </p>
  <ul class="tickets">
    {#each linked as ticket (ticket.id)}
      {@const changes = describeChanges(ticket, scope)}
      <li>
        <label class="ticket">
          <input
            type="checkbox"
            checked={picked.includes(ticket.id)}
            onchange={() => (picked = togglePicked(picked, ticket, linked))}
          />
          <span class="min-w-0 flex-1">
            <span class={["block truncate", ticket.completed && "completed"]}>
              {ticket.title}
            </span>
            {#if changes.length > 0}
              <span class="changes">{changes.join(" · ")}</span>
            {/if}
          </span>
        </label>
      </li>
    {/each}
  </ul>
</section>

<style lang="postcss">
  @reference "tailwindcss";

  .picker {
    @apply flex min-h-0 flex-col gap-2;
  }

  .title {
    @apply min-w-0 flex-1 text-sm/5 font-medium text-white;
  }

  .hint {
    @apply text-[13px]/5 text-slate-400;
  }

  .tickets {
    @apply min-h-0 overflow-y-auto rounded-lg bg-white/3 p-1.5 ring-1 ring-white/10;
  }

  .ticket {
    @apply flex cursor-pointer items-start gap-3 rounded-md px-1.5 py-1.5 text-sm/5 text-slate-200 hover:bg-white/4;

    input {
      @apply mt-0.5 size-4 shrink-0 accent-pink-500;
    }
  }

  .completed {
    @apply text-slate-400 line-through;
  }

  .changes {
    @apply block text-xs/5 text-amber-200;
  }
</style>
