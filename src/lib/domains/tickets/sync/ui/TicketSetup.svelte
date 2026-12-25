<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import {
  type NotionTickets,
  notionDatabaseQueryOptions,
} from "#domains/planning";
import { teamQueryOptions } from "#domains/team";
import Button from "#shared/ui/atoms/Button.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import { createSetTicketSetupMutation } from "../api/mutations";
import TicketSetupForm from "./TicketSetupForm.svelte";

/**
 * Picks the database of the tickets and its columns. Once there's one, saves the changes right away: the first one is only
 * saved with the first synchronization.
 */
type TicketSetupProps = {
  onDone: (setup: NotionTickets) => void;
  onCancel: () => void;
};
const { onDone, onCancel }: TicketSetupProps = $props();

const formId = $props.id();
const chantiersSetup = createQuery(() => notionDatabaseQueryOptions);
const current = $derived(chantiersSetup.data?.tickets);
const team = createQuery(() => teamQueryOptions);
let picked = $state<NotionTickets | null>(null);
const save = createSetTicketSetupMutation();

const submit = async () => {
  if (!picked || save.isPending) return;
  const setup = $state.snapshot(picked);
  if (!current) {
    onDone(setup);
    return;
  }
  // Its failure is shown from the mutation
  await save.mutateAsync(setup).then(
    () => onDone(setup),
    () => {},
  );
};
</script>

<div class="content">
  <TicketSetupForm
    id={formId}
    onPicked={(setup) => (picked = setup)}
    onSubmit={submit}
  />
  {#if current && picked && picked.dataSourceId !== current.dataSourceId}
    <p class="note" role="status">
      The tickets of {current.title || "the current database"} won't follow
      Notion anymore: those that nobody used go away.
    </p>
  {/if}
</div>
{#if save.isError}
  <ErrorBanner
    title="Could not save the setup"
    error={save.error}
    onDismiss={() => save.reset()}
  />
{/if}
{#if team.data && picked}
  <p class="hint">
    Your team {team.data.name} gets the same setup with your next push.
  </p>
{/if}
<footer class="footer">
  <Button variant="ghost" disabled={save.isPending} onclick={onCancel}>
    Cancel
  </Button>
  <Button type="submit" form={formId} disabled={!picked || save.isPending}>
    {save.isPending ? "Saving…" : current ? "Save" : "Continue"}
  </Button>
</footer>

<style lang="postcss">
  @reference "tailwindcss";

  .content {
    @apply -mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-1;
  }

  .note {
    @apply rounded-lg bg-amber-300/8 px-3 py-2 text-[13px]/5 text-amber-200;
  }

  .hint {
    @apply text-[13px]/5 text-slate-400;
  }

  .footer {
    @apply flex shrink-0 items-center justify-end gap-3 pt-4;
  }
</style>
