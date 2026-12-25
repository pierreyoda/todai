<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import { createSetNotionDatabaseMutation } from "../api/mutations";
import { notionDatabaseColumnsQueryOptions } from "../api/queries";
import type {
  FoundDatabase,
  NotionDatabase as NotionDatabaseType,
} from "../model/notionTypes";
import NotionColumnsForm from "./NotionColumnsForm.svelte";
import NotionDatabasePicker from "./NotionDatabasePicker.svelte";

/** Picks the Notion database that the chantiers come from, then which of its columns tell what. */
type NotionSetupProps = {
  /** The one used until now, if any. */
  current?: NotionDatabaseType;
  /** The name of the workspace's team, if it has one. */
  team?: string;
  onSaved: () => void;
  /** Once it's not used anymore. */
  onStopped: () => void;
  onCancel: () => void;
};
const { current, team, onSaved, onStopped, onCancel }: NotionSetupProps =
  $props();

const formId = $props.id();
// svelte-ignore state_referenced_locally: the one to start from
let picked = $state<FoundDatabase | null>(current ?? null);
const columns = createQuery(() => ({
  ...notionDatabaseColumnsQueryOptions(picked?.dataSourceId ?? ""),
  enabled: !!picked,
}));
const title = $derived(columns.data?.title || picked?.title || "Untitled");
/** What the columns form gives: `null` until it's complete. */
let database = $state<NotionDatabaseType | null>(null);

const save = createSetNotionDatabaseMutation();
const replacing = $derived(
  !!current && !!picked && picked.dataSourceId !== current.dataSourceId,
);

const pick = (found: FoundDatabase | null) => {
  database = null;
  save.reset();
  picked = found;
};

const submit = async () => {
  if (!database || save.isPending) return;
  // Once the workspace is up to date with it. Its failure is shown from the mutation
  await save.mutateAsync(database).then(onSaved, () => {});
};
const stop = () => save.mutateAsync(null).then(onStopped, () => {});
</script>

<div class="content">
  {#if !picked}
    <NotionDatabasePicker onPicked={pick} />
  {:else}
    <div class="picked">
      <p class="min-w-0 flex-1 truncate">
        <span class="text-slate-400">Database</span>
        <span class="ml-2 font-medium text-white">{title}</span>
      </p>
      <Button variant="secondary" size="sm" onclick={() => pick(null)}>
        Pick another
      </Button>
    </div>
    {#if replacing}
      <p class="note" role="status">
        The chantiers imported from {current?.title || "the current database"}
        stay in todai with their tickets, but won't follow Notion anymore.
      </p>
    {/if}
    {#if columns.isPending}
      <p class="hint" role="status">Asking Notion for its columns…</p>
    {:else if columns.isError}
      <ErrorBanner
        title="Could not read its columns"
        error={columns.error}
      />
    {:else}
      {#key picked.dataSourceId}
        <NotionColumnsForm
          id={formId}
          dataSourceId={picked.dataSourceId}
          columns={columns.data}
          onPicked={(next) => (database = next)}
          onSubmit={submit}
        />
      {/key}
    {/if}
  {/if}
</div>
{#if save.isError}
  <ErrorBanner
    title="Could not save the Notion database"
    error={save.error}
    onDismiss={() => save.reset()}
  />
{/if}
{#if team && picked}
  <p class="hint">Your team {team} gets the same database with your next push.</p>
{/if}
<footer class="footer">
  {#if current}
    <ConfirmButton
      variant="ghost"
      class="mr-auto text-red-400!"
      title="The chantiers stay in todai with their tickets, but won't follow Notion anymore"
      disabled={save.isPending}
      onclick={stop}
    >
      Stop using {current.title || "this database"}
    </ConfirmButton>
  {/if}
  <Button variant="ghost" onclick={onCancel}>Cancel</Button>
  {#if picked}
    <Button type="submit" form={formId} disabled={!database || save.isPending}>
      {save.isPending ? "Saving…" : current ? "Save" : "Continue"}
    </Button>
  {/if}
</footer>

<style lang="postcss">
  @reference "tailwindcss";

  .content {
    @apply -mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-1;
  }

  .picked {
    @apply flex items-center gap-3 rounded-lg bg-white/3 px-3 py-2 ring-1 ring-white/10;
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
