<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { dateToTodaiDate, formatWeek } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Form from "#shared/ui/organisms/Form.svelte";
import List from "#shared/ui/organisms/List.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import { createSetNotionSprintsMutation } from "../api/mutations";
import {
  notionDatabaseQueryOptions,
  sprintSetupChoicesQueryOptions,
  sprintsPreviewQueryOptions,
} from "../api/queries";
import type { NotionSprints } from "../model/notionTypes";
import {
  describeChange,
  hasSprintsLeft,
  type PickedDates,
  pickedSprints,
  suggestedDates,
} from "../model/sprintSetup";

/**
 * Gets the sprints from Notion: finds their database, then tells what they give before anything changes. For a workspace
 * connected to Notion. To be mounted while shown only.
 */
type SprintsNotionModalProps = {
  /** Bindable. */
  show: boolean;
  /** The name of the workspace's team, if it has one. */
  team?: string;
};
let { show = $bindable(), team }: SprintsNotionModalProps = $props();

const formId = $props.id();
const notion = createQuery(() => notionDatabaseQueryOptions);
const current = $derived(notion.data?.sprints?.database);

/** The database that the user picked, if they did. */
let pickedId = $state<string | null>(null);
const choices = createQuery(() => ({
  ...sprintSetupChoicesQueryOptions(pickedId),
  enabled: !!notion.data,
}));
const columns = $derived(choices.data?.columns ?? null);
const dataSourceId = $derived(pickedId ?? choices.data?.dataSourceId ?? null);
const databases = $derived(choices.data?.databases ?? []);
/** Kept once the columns of another database are asked for. */
let known = $state.raw<typeof databases>([]);
$effect(() => {
  if (databases.length > 0) known = databases;
});
const options = $derived(databases.length > 0 ? databases : known);

/** The columns that the user picked in the database `of`, if they did. */
let changed = $state<(PickedDates & { of: string | null }) | null>(null);
const dates = $derived<PickedDates>(
  changed?.of === dataSourceId && changed
    ? changed
    : columns
      ? suggestedDates(columns)
      : { start: null, end: null },
);
const setup = $derived<NotionSprints | null>(
  columns && dataSourceId ? pickedSprints(dataSourceId, columns, dates) : null,
);
const preview = createQuery(() => ({
  ...sprintsPreviewQueryOptions(setup as NotionSprints),
  enabled: !!setup,
}));
const isUseful = $derived(
  !!preview.data && hasSprintsLeft(preview.data, dateToTodaiDate(new Date())),
);

const save = createSetNotionSprintsMutation();
const close = () => (show = false);
const submit = async () => {
  if (!setup || !isUseful) return;
  // Its failure is shown from the mutation
  await save.mutateAsync(setup).then(close, () => {});
};
const stop = () => save.mutateAsync(null).then(close, () => {});
</script>

<Modal
  title={current ? "Sprints from Notion" : "Get sprints from Notion"}
  bind:show
  size="lg"
  actions={notion.isSuccess ? actions : undefined}
>
  {#if notion.isError}
    <ErrorBanner
      title="Could not read the workspace's Notion database"
      error={notion.error}
    />
  {:else if notion.isSuccess && !notion.data}
    <InlineMessage title="Set the Notion database of your chantiers first">
      todai finds your sprints from there: it's the one that is related to them.
    </InlineMessage>
  {:else if notion.isSuccess}
    <Form id={formId} onSubmit={submit} pending={save.isPending}>
      {#if choices.isSuccess && options.length === 0}
        <InlineMessage tone="warning" role="alert">
          Neither your chantiers nor their tickets are related to sprints in
          Notion: none of their databases has a date.
        </InlineMessage>
      {:else if options.length > 0}
        <FieldSelect
          label="Database"
          placeholder="Pick a database…"
          options={options.map((database) => ({
            value: database.dataSourceId,
            label: database.name || "Untitled",
          }))}
          disabled={save.isPending}
          bind:value={
            () => dataSourceId,
            (value) => {
              pickedId = value;
              save.reset();
            }
          }
        />
      {/if}
      {#if choices.isPending}
        <LoadingState size="sm" label="Looking for your sprints in Notion…" />
      {:else if choices.isError}
        <ErrorBanner title="Could not read Notion" error={choices.error} />
      {:else if columns && columns.dates.length === 0}
        <InlineMessage tone="warning" role="alert">
          This database has no date column, which todai needs to know when each
          sprint is. Pick another one.
        </InlineMessage>
      {:else if columns}
        <div class="grid grid-cols-2 gap-4">
          <FieldSelect
            label="First day"
            options={columns.dates.map(({ id, name }) => ({ value: id, label: name }))}
            disabled={save.isPending}
            bind:value={
              () => dates.start,
              (start) =>
                (changed = {
                  of: dataSourceId,
                  start,
                  end: dates.end === start ? null : dates.end,
                })
            }
          />
          <FieldSelect
            label="Last day"
            options={[
              { value: null, label: "The end of the first one" },
              ...columns.dates
                .filter(({ id }) => id !== dates.start)
                .map(({ id, name }) => ({ value: id, label: name })),
            ]}
            disabled={save.isPending}
            bind:value={
              () => dates.end,
              (end) => (changed = { of: dataSourceId, start: dates.start, end })
            }
          />
        </div>
        <Section aria-label="What you get" gap="md">
          {#if preview.isPending}
            <LoadingState size="sm" label="Reading the sprints…" />
          {:else if preview.isError}
            <ErrorBanner title="Could not read the sprints" error={preview.error} />
          {:else if !isUseful}
            <InlineMessage tone="warning" role="alert">
              This database has no current or upcoming sprint, as read from
              {dates.end ? "these columns" : "this column"}.
            </InlineMessage>
          {:else}
            <List framed divided label="Sprints">
              {#each preview.data as sprint, index (index)}
                <ListItem title={sprint.name}>
                  {#snippet trailing()}
                    <Text as="span" tabular>
                      {formatWeek({ start: sprint.startDay, end: sprint.endDay })}
                    </Text>
                    <!-- As wide for all, so that the days line up -->
                    <Text as="span" size="small" level="muted" align="end" class="w-56">
                      {describeChange(sprint)}
                    </Text>
                  {/snippet}
                </ListItem>
              {/each}
            </List>
            <Text size="small" level="muted">
              The next ones arrive on their own, three ahead. Their names and
              their days follow Notion, and their goals stay yours.
            </Text>
          {/if}
        </Section>
      {/if}
    </Form>
    {#if save.isError}
      <ErrorBanner
        title="Could not change the sprints"
        error={save.error}
        onDismiss={() => save.reset()}
      />
    {/if}
    {#if team && isUseful}
      <Text size="small" level="muted" class="mt-auto">
        Your team {team} gets them too with your next push.
      </Text>
    {/if}
  {/if}
</Modal>

{#snippet actions()}
  {#if notion.data && current}
    <ConfirmButton
      variant="ghost"
      tone="danger"
      class="mr-auto"
      title="The sprints with tickets or a goal stay in todai as your own. The others are deleted."
      disabled={save.isPending}
      onclick={stop}
    >
      Stop using {current.title || "this database"}
    </ConfirmButton>
  {/if}
  <Button variant="ghost" onclick={close}>Cancel</Button>
  {#if notion.data}
    <Button
      type="submit"
      form={formId}
      disabled={!setup || !isUseful}
      pending={save.isPending}
    >
      {current ? "Save" : "Get these sprints"}
    </Button>
  {:else}
    <Button onclick={() => goto(resolve("/(workspace)/chantiers"))}>
      Go to the chantiers
    </Button>
  {/if}
{/snippet}
