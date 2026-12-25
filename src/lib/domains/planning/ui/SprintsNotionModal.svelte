<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { dateToTodaiDate, formatWeek } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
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
const submit = async (event: SubmitEvent) => {
  event.preventDefault();
  if (!setup || !isUseful || save.isPending) return;
  // Its failure is shown from the mutation
  await save.mutateAsync(setup).then(close, () => {});
};
const stop = () => save.mutateAsync(null).then(close, () => {});
</script>

<Modal bind:show size="lg">
  {#snippet header()}
    {current ? "Sprints from Notion" : "Get sprints from Notion"}
  {/snippet}
  {#if notion.isError}
    <ErrorBanner
      title="Could not read the workspace's Notion database"
      error={notion.error}
    />
  {:else if notion.isSuccess && !notion.data}
    <div class="content">
      <p class="text-sm font-medium text-white">
        Set the Notion database of your chantiers first
      </p>
      <p class="hint">
        todai finds your sprints from there: it's the one that is related to
        them.
      </p>
    </div>
    <footer class="footer">
      <Button variant="ghost" onclick={close}>Cancel</Button>
      <Button onclick={() => goto(resolve("/(workspace)/chantiers"))}>
        Go to the chantiers
      </Button>
    </footer>
  {:else if notion.isSuccess}
    <form id={formId} class="content" onsubmit={submit}>
      {#if choices.isSuccess && options.length === 0}
        <p class="hint" role="alert">
          Neither your chantiers nor their tickets are related to sprints in
          Notion: none of their databases has a date.
        </p>
      {:else if options.length > 0}
        <FieldSelect
          label="Database"
          options={[
            ...(dataSourceId ? [] : [{ value: null, label: "Pick a database…" }]),
            ...options.map((database) => ({
              value: database.dataSourceId,
              label: database.name || "Untitled",
            })),
          ]}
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
        <p class="hint" role="status">Looking for your sprints in Notion…</p>
      {:else if choices.isError}
        <ErrorBanner title="Could not read Notion" error={choices.error} />
      {:else if columns && columns.dates.length === 0}
        <p class="hint" role="alert">
          This database has no date column, which todai needs to know when each
          sprint is. Pick another one.
        </p>
      {:else if columns}
        <div class="dates">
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
        <section class="preview" aria-label="What you get">
          {#if preview.isPending}
            <p class="hint" role="status">Reading the sprints…</p>
          {:else if preview.isError}
            <ErrorBanner title="Could not read the sprints" error={preview.error} />
          {:else if !isUseful}
            <p class="hint needed" role="alert">
              This database has no current or upcoming sprint, as read from
              {dates.end ? "these columns" : "this column"}.
            </p>
          {:else}
            <ul class="sprints">
              {#each preview.data as sprint, index (index)}
                <li class="sprint">
                  <span class="min-w-0 flex-1 truncate font-medium text-white">
                    {sprint.name}
                  </span>
                  <span class="shrink-0 text-slate-300 tabular-nums">
                    {formatWeek({ start: sprint.startDay, end: sprint.endDay })}
                  </span>
                  <span class="change">{describeChange(sprint)}</span>
                </li>
              {/each}
            </ul>
            <p class="hint">
              The next ones arrive on their own, three ahead. Their names and
              their days follow Notion, and their goals stay yours.
            </p>
          {/if}
        </section>
      {/if}
    </form>
    {#if save.isError}
      <ErrorBanner
        title="Could not change the sprints"
        error={save.error}
        onDismiss={() => save.reset()}
      />
    {/if}
    {#if team && isUseful}
      <p class="hint">Your team {team} gets them too with your next push.</p>
    {/if}
    <footer class="footer">
      {#if current}
        <ConfirmButton
          variant="ghost"
          class="mr-auto text-red-400!"
          title="The sprints with tickets or a goal stay in todai as your own. The others are deleted."
          disabled={save.isPending}
          onclick={stop}
        >
          Stop using {current.title || "this database"}
        </ConfirmButton>
      {/if}
      <Button variant="ghost" onclick={close}>Cancel</Button>
      <Button
        type="submit"
        form={formId}
        disabled={!setup || !isUseful || save.isPending}
      >
        {save.isPending ? "Saving…" : current ? "Save" : "Get these sprints"}
      </Button>
    </footer>
  {/if}
</Modal>

<style lang="postcss">
  @reference "tailwindcss";

  .content {
    @apply -mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-1;
  }

  .dates {
    @apply grid grid-cols-2 gap-4;
  }

  .preview {
    @apply flex flex-col gap-3;
  }

  .sprints {
    @apply flex flex-col divide-y divide-white/5 rounded-lg bg-white/3 ring-1 ring-white/10;
  }

  .sprint {
    @apply flex items-center gap-4 px-3.5 py-2 text-sm/5;
  }

  /* As wide for all, so that the days line up */
  .change {
    @apply w-56 shrink-0 text-right text-[13px]/5 text-slate-400;
  }

  .hint {
    @apply text-[13px]/5 text-slate-400;

    &.needed {
      @apply text-amber-300;
    }
  }

  .footer {
    @apply flex shrink-0 items-center justify-end gap-3 pt-4;
  }
</style>
