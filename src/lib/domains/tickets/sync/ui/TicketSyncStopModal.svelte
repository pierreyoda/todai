<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Text from "#shared/ui/atoms/Text.svelte";
import ConfirmDialog from "#shared/ui/organisms/ConfirmDialog.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { createStopTicketSyncMutation } from "../api/mutations";
import { ticketSyncStopQueryOptions } from "../api/queries";
import { describeStop } from "../model/messages";
import type { SyncScope } from "../model/types";

/** Stops the synchronization of these tickets, once told what becomes of them. To be mounted while shown only. */
type TicketSyncStopModalProps = {
  /** Bindable. */
  show: boolean;
  scope: SyncScope;
};
let { show = $bindable(), scope }: TicketSyncStopModalProps = $props();

const stopped = createQuery(() => ticketSyncStopQueryOptions(scope));
const close = () => (show = false);
const stop = createStopTicketSyncMutation({ onSuccess: close });
</script>

<ConfirmDialog
  bind:show
  title="Stop syncing the tickets?"
  confirmLabel="Stop syncing"
  disabled={!stopped.data}
  pending={stop.isPending}
  onConfirm={() => stop.mutate(scope)}
>
  <Stack gap="md">
    {#if stopped.data}
      {#each describeStop(stopped.data, scope.kind) as line (line)}
        <Text>{line}</Text>
      {/each}
    {:else if stopped.isError}
      <ErrorBanner title="Could not count the tickets" error={stopped.error} />
    {/if}
    <Text>Nothing changes in Notion.</Text>
    {#if stop.isError}
      <ErrorBanner title="Could not stop" error={stop.error} />
    {/if}
  </Stack>
</ConfirmDialog>
