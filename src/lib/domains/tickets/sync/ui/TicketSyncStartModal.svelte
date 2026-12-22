<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import {
  type NotionTickets,
  notionDatabaseQueryOptions,
} from "#domains/planning";
import ErrorBanner from "#shared/ui/ErrorBanner.svelte";
import Modal from "#shared/ui/Modal.svelte";
import type { SyncScope } from "../model/types";
import TicketSetup from "./TicketSetup.svelte";
import TicketSyncStart from "./TicketSyncStart.svelte";

/**
 * Starts to sync the tickets of a chantier or of a sprint with Notion: once their database is set, for the first one. To be
 * mounted while shown only.
 */
type TicketSyncStartModalProps = {
  /** Bindable. */
  show: boolean;
  scope: SyncScope;
  /** The one of the chantier, or of the sprint. */
  name: string;
};
let { show = $bindable(), scope, name }: TicketSyncStartModalProps = $props();

const database = createQuery(() => notionDatabaseQueryOptions);
/** The first setup of the workspace, as just picked: it's saved with the start. */
let picked = $state<NotionTickets | null>(null);
const setup = $derived(database.data?.tickets ?? picked);
let changing = $state(false);

const close = () => (show = false);
</script>

<Modal bind:show size="lg">
  {#snippet header()}
    {setup && !changing
      ? "Sync the tickets from Notion"
      : "Where are your tickets in Notion?"}
  {/snippet}
  {#if database.isError}
    <ErrorBanner
      title="Could not read the workspace's Notion database"
      error={database.error}
    />
  {:else if database.isSuccess}
    {#if setup && !changing}
      <TicketSyncStart
        {scope}
        {name}
        {setup}
        onChange={() => (changing = true)}
        onDone={close}
        onCancel={close}
      />
    {:else}
      <TicketSetup
        onDone={(done) => {
          picked = done;
          changing = false;
        }}
        onCancel={() => {
          if (changing) changing = false;
          else close();
        }}
      />
    {/if}
  {/if}
</Modal>
