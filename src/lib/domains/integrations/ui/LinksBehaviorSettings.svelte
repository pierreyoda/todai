<script lang="ts">
import type { Workspace } from "#domains/workspaces";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import { createSetLinksBehaviorsMutation } from "../api/mutations";

type LinksBehaviorSettingsProps = {
  workspace: Workspace;
};
const { workspace }: LinksBehaviorSettingsProps = $props();

const legendId = $props.id();
const update = createSetLinksBehaviorsMutation();

// Follow the workspace's settings (once saved, or for another workspace), edited here until then
let autoRefresh = $derived(workspace.linksAutoRefresh);
let suggestDone = $derived(workspace.linksSuggestDone);
let pasteToCreate = $derived(workspace.linksPasteToCreate);

const save = () =>
  update.mutate({
    id: workspace.id,
    linksAutoRefresh: autoRefresh,
    linksSuggestDone: suggestDone,
    linksPasteToCreate: pasteToCreate,
  });
</script>

<section class="settings" aria-labelledby={legendId}>
  <h3 id={legendId} class="title">Behavior</h3>
  {#if update.isError}
    <ErrorBanner
      title="Could not save the links settings"
      error={update.error}
      onDismiss={() => update.reset()}
    />
  {/if}
  <FieldCheckbox
    label="Keep links up to date while todai is open"
    description="Open pull requests, issues and Notion pages: every 10 minutes, and when you come back to todai. Merged, closed or completed ones: once a day. Otherwise, only when a link is added, or refreshed from its details."
    bind:checked={autoRefresh}
    disabled={update.isPending}
    onchange={save}
  />
  <FieldCheckbox
    label="Suggest completing a ticket once its link is done"
    description="A merged pull request, a completed issue, or a Notion page whose status is in its Complete group shows “mark as done” on its ticket. Only the tickets synced with Notion are completed on their own."
    bind:checked={suggestDone}
    disabled={update.isPending}
    onchange={save}
  />
  <FieldCheckbox
    label="Offer to create a ticket from a pasted link"
    description="In “Add a new ticket”, a pasted pull request, issue or Notion page lends its title to the ticket."
    bind:checked={pasteToCreate}
    disabled={update.isPending}
    onchange={save}
  />
</section>

<style lang="postcss">
  @reference "tailwindcss";

  .settings {
    /* Layout */
    @apply flex flex-col gap-4 p-4;
    /* Surface: barely lifted from the background, like the cards above */
    @apply rounded-xl bg-white/3 ring-1 ring-white/10;
  }

  .title {
    @apply text-sm/5 font-semibold text-white;
  }
</style>
