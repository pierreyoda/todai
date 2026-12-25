<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ButtonGroup from "#shared/ui/molecules/ButtonGroup.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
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

<ScrollArea padding="xs" class="-mx-1 flex flex-1 flex-col gap-4">
  {#if !picked}
    <NotionDatabasePicker onPicked={pick} />
  {:else}
    <ListItem as="div" variant="card" {title}>
      {#snippet leading()}
        <Text as="span" level="muted">Database</Text>
      {/snippet}
      {#snippet trailing()}
        <Button variant="secondary" size="sm" onclick={() => pick(null)}>
          Pick another
        </Button>
      {/snippet}
    </ListItem>
    {#if replacing}
      <InlineMessage tone="warning">
        The chantiers imported from {current?.title || "the current database"}
        stay in todai with their tickets, but won't follow Notion anymore.
      </InlineMessage>
    {/if}
    {#if columns.isPending}
      <LoadingState size="sm" label="Asking Notion for its columns…" />
    {:else if columns.isError}
      <ErrorBanner title="Could not read its columns" error={columns.error} />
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
</ScrollArea>
{#if save.isError}
  <ErrorBanner
    title="Could not save the Notion database"
    error={save.error}
    onDismiss={() => save.reset()}
  />
{/if}
{#if team && picked}
  <Text size="small" level="muted">
    Your team {team} gets the same database with your next push.
  </Text>
{/if}
<ButtonGroup align="end" class="shrink-0">
  {#if current}
    <ConfirmButton
      variant="ghost"
      tone="danger"
      class="mr-auto"
      title="The chantiers stay in todai with their tickets, but won't follow Notion anymore"
      disabled={save.isPending}
      onclick={stop}
    >
      Stop using {current.title || "this database"}
    </ConfirmButton>
  {/if}
  <Button variant="ghost" onclick={onCancel}>Cancel</Button>
  {#if picked}
    <Button
      type="submit"
      form={formId}
      disabled={!database}
      pending={save.isPending}
    >
      {current ? "Save" : "Continue"}
    </Button>
  {/if}
</ButtonGroup>
