<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import { notionDatabaseQueryOptions } from "../api/queries";
import NotionPages from "./NotionPages.svelte";
import NotionSetup from "./NotionSetup.svelte";

/**
 * Imports chantiers from Notion: once its database is set, picks them among its pages. For a workspace connected to
 * Notion. To be mounted while shown only.
 */
type NotionImportModalProps = {
  /** Bindable. */
  show: boolean;
  /** The ID of the user in Notion. */
  userId: string;
  /** The name of the workspace's team, if it has one. */
  team?: string;
  /** Only these pages, e.g. those suggested. */
  pageIds?: readonly string[];
  /** Starts from the setup of the database. */
  startsWithSetup?: boolean;
};
let {
  show = $bindable(),
  userId,
  team,
  pageIds,
  startsWithSetup = false,
}: NotionImportModalProps = $props();

const setup = createQuery(() => notionDatabaseQueryOptions);
/** Whether the user changes the database, or its columns, rather than picks its pages. */
// svelte-ignore state_referenced_locally: only at first
let changing = $state(startsWithSetup);

const close = () => (show = false);
</script>

<Modal bind:show size="lg">
  {#snippet header()}
    {setup.data && !changing
      ? "Import chantiers from Notion"
      : "Where are your chantiers in Notion?"}
  {/snippet}
  {#if setup.isError}
    <ErrorBanner
      title="Could not read the workspace's Notion database"
      error={setup.error}
    />
  {:else if setup.isSuccess}
    {#if setup.data && !changing}
      <NotionPages
        setup={setup.data}
        {userId}
        {team}
        {pageIds}
        onChange={() => (changing = true)}
        onClose={close}
      />
    {:else}
      <NotionSetup
        current={setup.data?.database}
        {team}
        onSaved={() => (changing = false)}
        onStopped={close}
        onCancel={() => {
          if (changing && !startsWithSetup) changing = false;
          else close();
        }}
      />
    {/if}
  {/if}
</Modal>
