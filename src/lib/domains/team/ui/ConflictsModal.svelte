<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/Button.svelte";
import ErrorBanner from "#shared/ui/ErrorBanner.svelte";
import Modal from "#shared/ui/Modal.svelte";
import { createResolveConflictMutation } from "../api/mutations";
import { teamConflictsQueryOptions } from "../api/queries";
import { describeSide, fieldLabel } from "../model/conflicts";
import type { Side, TeamConflict } from "../model/types";
import { syncWindows } from "../state/syncWindows.svelte";
import { createTeamMembers } from "../state/teamMembers.svelte";

/** What both the user and their team changed, to pick a value of: closing it leaves the rest for later. */
type ConflictsModalProps = {
  show: boolean;
};
let { show = $bindable() }: ConflictsModalProps = $props();

const members = createTeamMembers();
const conflicts = createQuery(() => teamConflictsQueryOptions);
const resolve = createResolveConflictMutation();
const isResolved = $derived(conflicts.data?.length === 0);
</script>

{#snippet choice(conflict: TeamConflict, side: Side, whose: string)}
  {@const value = describeSide(conflict, side, members.nameOf)}
  <button
    type="button"
    class="choice"
    disabled={resolve.isPending}
    onclick={() => resolve.mutate({ conflict, side })}
  >
    <span class="whose">{whose}</span>
    <span class={["value", value === null && "none"]}>{value ?? "None"}</span>
  </button>
{/snippet}

<Modal bind:show size={isResolved ? "md" : "lg"}>
  {#snippet header()}
    Conflicts
  {/snippet}
  <div class="body">
    {#if conflicts.isError}
      <ErrorBanner
        title="Could not load the conflicts"
        error={conflicts.error}
      />
    {:else if !conflicts.data}
      <p class="text" role="status">Loading the conflicts…</p>
    {:else if isResolved}
      <p class="text" role="status">
        No conflicts left. Push to share what you kept with your team.
      </p>
    {:else}
      <p class="text">
        You and your team changed the same things. Pick what to keep: until
        then, this workspace has your values, and nothing can be pushed.
      </p>
      {#if resolve.isError}
        <ErrorBanner
          title="Could not resolve this conflict"
          error={resolve.error}
          onDismiss={() => resolve.reset()}
        />
      {/if}
      <ul class="conflicts">
        {#each conflicts.data as conflict (`${conflict.path} ${conflict.field}`)}
          {@const author =
            conflict.teamAuthor && members.nameOf(conflict.teamAuthor)}
          <li class="conflict">
            <h3 class="item">
              <span class="name">{conflict.name || "(untitled)"}</span>
              <span class="field">
                {fieldLabel(conflict.field)} of the {conflict.kind}
              </span>
            </h3>
            <div class="choices">
              {@render choice(conflict, "local", "You")}
              {@render choice(
                conflict,
                "team",
                author ? `Your team, by ${author}` : "Your team",
              )}
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
  {#snippet actions()}
    <Button style="plain" onclick={() => (show = false)}>
      {isResolved ? "Close" : "Later"}
    </Button>
    {#if isResolved}
      <Button onclick={() => syncWindows.open("push")}>Push…</Button>
    {/if}
  {/snippet}
</Modal>

<style lang="postcss">
  @reference "tailwindcss";

  .body {
    @apply flex min-h-0 flex-1 flex-col gap-4;
  }

  .text {
    @apply text-sm/6 text-slate-300;
  }

  .conflicts {
    @apply flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto;
  }

  .conflict {
    @apply flex flex-col gap-2 rounded-xl bg-white/3 p-3 ring-1 ring-white/10 ring-inset;
  }

  .item {
    @apply flex items-baseline justify-between gap-4;
  }

  .name {
    @apply min-w-0 truncate text-sm/5 font-medium text-white;
  }

  .field {
    @apply shrink-0 text-xs/5 text-slate-400;
  }

  .choices {
    @apply grid grid-cols-2 gap-2;
  }

  .choice {
    @apply flex min-w-0 cursor-pointer flex-col gap-1 rounded-lg bg-white/3 px-3 py-2 text-left ring-1 ring-white/10 ring-inset;
    @apply transition-colors hover:bg-white/8 hover:ring-pink-400/60 disabled:cursor-default disabled:opacity-60;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .whose {
    @apply text-xs/4 font-medium text-slate-400;
  }

  .value {
    /* Whole, even a long description: the difference may be at its end */
    @apply text-sm/5 wrap-anywhere whitespace-pre-wrap text-white;

    &.none {
      @apply text-slate-500;
    }
  }
</style>
