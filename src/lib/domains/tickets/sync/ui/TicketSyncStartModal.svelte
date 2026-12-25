<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import {
  type NotionTickets,
  notionDatabaseQueryOptions,
} from "#domains/planning";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import type { SyncScope } from "../model/types";
import SprintSyncStart from "./SprintSyncStart.svelte";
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
  /** Whether it's a sprint whose tickets are already synced: to pick other teams. */
  isSynced?: boolean;
};
let {
  show = $bindable(),
  scope,
  name,
  isSynced = false,
}: TicketSyncStartModalProps = $props();

const database = createQuery(() => notionDatabaseQueryOptions);
/** The first setup of the workspace, as just picked: it's saved with the start. */
let picked = $state<NotionTickets | null>(null);
const setup = $derived(database.data?.tickets ?? picked);
let changing = $state(false);
/** For a sprint, its teams first. */
let isPicking = $state(true);
const isSettingUp = $derived(!setup || changing);

const close = () => (show = false);
</script>

<Modal
  bind:show
  size={scope.kind === "sprint" && isPicking && !isSettingUp ? "md" : "lg"}
>
  {#snippet header()}
    {#if isSettingUp}
      Where are your tickets in Notion?
    {:else if isSynced}
      Teams of {name}
    {:else if scope.kind === "sprint"}
      Sync the tickets of {name}
    {:else}
      Sync the tickets from Notion
    {/if}
  {/snippet}
  {#if database.isError}
    <ErrorBanner
      title="Could not read the workspace's Notion database"
      error={database.error}
    />
  {:else if database.isSuccess}
    {#if setup && !changing && scope.kind === "sprint"}
      <SprintSyncStart
        id={scope.id}
        {name}
        {setup}
        {isSynced}
        bind:isPicking
        onChange={() => (changing = true)}
        onDone={close}
        onCancel={close}
      />
    {:else if setup && !changing}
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
          isPicking = true;
        }}
        onCancel={() => {
          if (!changing) {
            close();
            return;
          }
          changing = false;
          isPicking = true;
        }}
      />
    {/if}
  {/if}
</Modal>
