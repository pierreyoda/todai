<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { notionDatabaseQueryOptions } from "#domains/planning";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { bulkEditQueryOptions } from "../../bulkEdit/api/queries";
import BulkEditSettingsModal from "../../bulkEdit/ui/BulkEditSettingsModal.svelte";
import { ticketStatusesQueryOptions } from "../api/queries";
import { completionDates } from "../model/dates";
import { anyOf } from "../model/messages";
import TicketSetupModal from "./TicketSetupModal.svelte";
import TicketStatusesModal from "./TicketStatusesModal.svelte";

/** The database of the synced tickets of the active workspace, their statuses that are almost done or cancelled, where their completion is read, and what a bulk edit changes, to change: in the integrations settings. */
const chantiers = createQuery(() => notionDatabaseQueryOptions);
const setup = $derived(chantiers.data?.tickets);
const query = createQuery(() => ticketStatusesQueryOptions);
const statuses = $derived(query.data?.statuses ?? []);
const almostDone = $derived(statuses.filter((it) => it.isAlmostDone));
const cancelled = $derived(statuses.filter((it) => it.isCancelled));
const completion = $derived(query.data && completionDates(query.data));
const bulkEdit = createQuery(() => bulkEditQueryOptions);
let showBulkEdit = $state(false);
let showSetup = $state(false);
let showStatuses = $state(false);
</script>

<!-- They come with the chantiers: nothing to tell without their database -->
{#if chantiers.data}
  <Section title="Synced tickets" level={4} size="control" divided>
    {#if setup}
      <Inline gap="sm">
        <Text class="flex-1">
          <Text as="span" level="strong" weight="medium">
            {setup.title || "Untitled"}</Text
          >:
          finished when {setup.statusColumn.name} is
          {anyOf(setup.finishedOptions)}
        </Text>
        <Button variant="secondary" size="xs" onclick={() => (showSetup = true)}>
          Change…
        </Button>
      </Inline>
      <!-- Notion tells them with the first synced tickets -->
      {#if statuses.length > 0}
        <Inline gap="sm">
          <Stack gap="xs" class="flex-1">
          <Text>
            {#if almostDone.length > 0}
              Almost done when {setup.statusColumn.name} is
              {anyOf(almostDone)}
            {:else}
              No status counts as almost done
            {/if}
          </Text>
          <Text>
            {#if cancelled.length > 0}
              Cancelled when {setup.statusColumn.name} is
              {anyOf(cancelled)}
            {:else}
              No status counts as cancelled
            {/if}
          </Text>
          {#if completion}
            <Text>
              {#if completion.columns.length > 0}
                Charts: completed on {anyOf(completion.columns)}
              {:else}
                Charts: completed on the last edit in Notion
              {/if}
            </Text>
            {#if completion.missing.length > 0}
              <Text size="small" level="muted">
                The date column of {anyOf(completion.missing)} is no longer in
                Notion: the charts use the last edit.
              </Text>
            {/if}
            {#if completion.columns.length > 0 && completion.without.length > 0}
              <Text size="small" level="muted">
                {anyOf(completion.without)} has no date column: the charts use
                the last edit.
              </Text>
            {/if}
          {/if}
          </Stack>
          <Button
            variant="secondary"
            size="xs"
            aria-label="Change the almost done and cancelled statuses, and the dates…"
            onclick={() => (showStatuses = true)}
          >
            Change…
          </Button>
        </Inline>
      {/if}
      {#if bulkEdit.data}
        <Inline gap="sm">
          <Text class="flex-1">
            {#if bulkEdit.data.options.length > 0}
              Bulk edit sets {bulkEdit.data.column.name} to
              {anyOf(bulkEdit.data.options)}
            {:else}
              Bulk edit: no status to set {bulkEdit.data.column.name} to yet
            {/if}
          </Text>
          <Button
            variant="secondary"
            size="xs"
            aria-label="Change the bulk edit…"
            onclick={() => (showBulkEdit = true)}
          >
            Change…
          </Button>
        </Inline>
      {/if}
      <Text size="small" level="muted">
        Their status in Notion completes them. Start or stop it from the page of
        each chantier or sprint.
      </Text>
    {:else}
      <Text size="small" level="muted">
        To get the tickets of a chantier or of a sprint from Notion, turn on
        “Sync the tickets from Notion” on its page.
      </Text>
    {/if}
  </Section>
{/if}
{#if showSetup}
  <TicketSetupModal bind:show={showSetup} />
{/if}
{#if showBulkEdit}
  <BulkEditSettingsModal bind:show={showBulkEdit} />
{/if}
{#if showStatuses}
  <TicketStatusesModal bind:show={showStatuses} />
{/if}
