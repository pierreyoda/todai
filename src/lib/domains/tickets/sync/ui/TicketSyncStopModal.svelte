<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Chantier } from "#domains/planning";
import Button from "#shared/ui/Button.svelte";
import ErrorBanner from "#shared/ui/ErrorBanner.svelte";
import Modal from "#shared/ui/Modal.svelte";
import { createStopTicketSyncMutation } from "../api/mutations";
import { ticketSyncStopQueryOptions } from "../api/queries";
import { describeStop } from "../model/messages";

/** Stops the synchronization of the tickets of a chantier, once told what becomes of them. To be mounted while shown only. */
type TicketSyncStopModalProps = {
  /** Bindable. */
  show: boolean;
  chantier: Chantier;
};
let { show = $bindable(), chantier }: TicketSyncStopModalProps = $props();

const scope = $derived({ kind: "chantier", id: chantier.id } as const);
const stopped = createQuery(() => ticketSyncStopQueryOptions(scope));
const close = () => (show = false);
const stop = createStopTicketSyncMutation({ onSuccess: close });
</script>

<Modal bind:show>
  {#snippet header()}
    Stop syncing the tickets?
  {/snippet}
  <div class="content">
    {#if stopped.data}
      {#each describeStop(stopped.data, scope.kind) as line (line)}
        <p>{line}</p>
      {/each}
    {:else if stopped.isError}
      <ErrorBanner title="Could not count the tickets" error={stopped.error} />
    {/if}
    <p>Nothing changes in Notion.</p>
    {#if stop.isError}
      <ErrorBanner title="Could not stop" error={stop.error} />
    {/if}
  </div>
  {#snippet actions()}
    <Button style="plain" disabled={stop.isPending} onclick={close}>
      Cancel
    </Button>
    <Button
      disabled={!stopped.data || stop.isPending}
      onclick={() => stop.mutate(scope)}
    >
      Stop syncing
    </Button>
  {/snippet}
</Modal>

<style lang="postcss">
  @reference "tailwindcss";

  .content {
    @apply flex flex-col gap-3 text-sm/6 text-slate-300;
  }
</style>
