<script lang="ts" module>
export type TicketFormData = Pick<
  Ticket,
  | "day"
  | "sprintId"
  | "chantierId"
  | "title"
  | "completed"
  | "urgent"
  | "tagIds"
  | "assignee"
>;
</script>

<script lang="ts">
  import type { Snippet } from "svelte";

  import type { Ticket } from "../model/types";
  import { SPRINT_FROM_NOTION, STATUS_FROM_NOTION } from "../sync/model/synced";
  import { type Day, dateToTodaiDate, isTodaiDate } from "#core/time";
  import Button from "#shared/ui/atoms/Button.svelte";
  import { DatePicker } from "#core/time";
  import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
  import FieldText from "#shared/ui/molecules/FieldText.svelte";
  import IconArrowTopRightOnSquare from "#shared/ui/icons/IconArrowTopRightOnSquare.svelte";
  import IconXMark from "#shared/ui/icons/IconXMark.svelte";
  import TicketAssigneeField from "./TicketAssigneeField.svelte";
  import TicketPlanningField from "./TicketPlanningField.svelte";
  import TicketTagsEditor from "./TicketTagsEditor.svelte";

  type TicketFormProps = (
    | {
        /** Editing an existing ticket. */
        data: TicketFormData;
      }
    | {
        /** Creating a new ticket. */
        data?: never;
      }
  ) & {
    onSubmit: (submittedData: TicketFormData) => void;
    /**
     * Under the title and `fields`, taking the height left: e.g. the ticket's description. Lays the form out in two
     * columns, its other fields on the side: the form must then be in a flex column of bounded height.
     */
    main?: Snippet;
    /**
     * Fields saved on their own rather than submitted, e.g. the ticket's links: under the title in two columns, before the
     * submit button otherwise.
     */
    fields?: Snippet;
    /** Next to the submit button, in two columns: e.g. what it saves. */
    hint?: string;
    /**
     * Set for a ticket whose title, completion and chantier come from its page in Notion: they're only shown. Opens this
     * page, if its address is known. So does its sprint if `isSprintLocked`.
     */
    synced?: { onOpen?: () => void; isSprintLocked: boolean };
  };
  const { data, onSubmit, main, fields, hint, synced }: TicketFormProps =
    $props();

  let editedDay = $state<Day | null>(
    (data ?? { day: dateToTodaiDate(new Date()) }).day,
  );
  let editedSprintId = $state(data?.sprintId ?? null);
  let editedChantierId = $state(data?.chantierId ?? null);
  let editedTitle = $state(data?.title ?? "");
  let editedCompleted = $state(data?.completed ?? false);
  let editedUrgent = $state(data?.urgent ?? false);
  let editedTagIds = $state(data?.tagIds ?? []);
  let editedAssignee = $state(data?.assignee ?? null);
  const valid = $derived(
    (editedDay === null || isTodaiDate(editedDay)) &&
      editedTitle.trim().length > 0,
  );

  const submit = () => {
    if (!valid) return;
    onSubmit({
      day: editedDay,
      sprintId: editedSprintId,
      chantierId: editedChantierId,
      completed: editedCompleted,
      title: editedTitle,
      urgent: editedUrgent,
      tagIds: editedTagIds,
      assignee: editedAssignee,
    });
  };
</script>

{#snippet submitButton()}
  <Button size="lg" type="submit" disabled={!valid} onclick={submit}>
    {#if data}
      Update
    {:else}
      Create
    {/if}
  </Button>
{/snippet}

{#snippet dayField()}
  <DatePicker bind:day={editedDay} label="Day" emptyLabel="No day" class="flex-1" />
  {#if editedDay}
    <Button
      variant="ghost"
      size="xs"
      class="shrink-0 text-slate-400! hover:text-white!"
      aria-label="Remove the day"
      title="Remove the day"
      onclick={() => (editedDay = null)}
    >
      <IconXMark />
    </Button>
  {/if}
{/snippet}

{#snippet planningFields()}
  <TicketPlanningField
    kind="sprint"
    bind:value={editedSprintId}
    disabled={!!synced?.isSprintLocked}
    title={synced?.isSprintLocked ? SPRINT_FROM_NOTION : undefined}
  />
  <TicketPlanningField
    kind="chantier"
    bind:value={editedChantierId}
    disabled={!!synced}
  />
{/snippet}

{#if main}
  <div class="columns">
    <div class="main">
      {#if synced}
        <div class="synced">
          <div class="min-w-0 flex-1">
            <p class="label">Title</p>
            <p class="synced-title">{editedTitle}</p>
            <p class="hint">
              {synced.isSprintLocked
                ? "Its title, status, sprint and chantier come from Notion"
                : "Its title, status and chantier come from Notion"}
            </p>
          </div>
          {#if synced.onOpen}
            <Button variant="secondary" size="sm" onclick={synced.onOpen}>
              <IconArrowTopRightOnSquare class="self-center" />
              Open in Notion
            </Button>
          {/if}
        </div>
      {:else}
        <FieldText bind:value={editedTitle} label="Title" />
      {/if}
      {@render fields?.()}
      {@render main()}
    </div>
    <div class="side">
      <!-- Raised onto the line of the title's label: its own line is 4px taller -->
      <FieldCheckbox
        color="pink"
        label="Completed"
        bind:checked={editedCompleted}
        disabled={!!synced}
        title={synced && STATUS_FROM_NOTION}
        class="-mt-0.5"
      />
      <FieldCheckbox
        color="red"
        label="Urgent"
        bind:checked={editedUrgent}
        class="shrink-0"
      />
      <div class="day">
        <span class="label">Day</span>
        {@render dayField()}
      </div>
      {@render planningFields()}
      <TicketAssigneeField bind:assignee={editedAssignee} />
      <TicketTagsEditor bind:tagIds={editedTagIds} />
    </div>
    <div class="footer">
      {#if hint}
        <p class="hint">{hint}</p>
      {/if}
      {@render submitButton()}
    </div>
  </div>
{:else}
  <div class="container">
    <FieldText bind:value={editedTitle} label="Title" />
    <div class="flex flex-col items-center gap-6">
      <FieldCheckbox
        label="Completed"
        bind:checked={editedCompleted}
        class="shrink-0"
      />
      <FieldCheckbox
        label="Urgent"
        bind:checked={editedUrgent}
        class="shrink-0"
      />
      <div class="flex items-center gap-2">
        {@render dayField()}
      </div>
    </div>
    {@render planningFields()}
    <TicketAssigneeField bind:assignee={editedAssignee} />
    <TicketTagsEditor bind:tagIds={editedTagIds} />
    {@render fields?.()}
    {@render submitButton()}
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .container {
    @apply flex flex-col gap-4 w-full;
  }

  /* What the ticket is on the left, taking the height left; its properties on the right */
  .columns {
    @apply grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_15.5rem] grid-rows-[minmax(0,1fr)_auto] gap-x-6 gap-y-4;
  }

  .main {
    @apply flex min-h-0 flex-col gap-4;
  }

  .side {
    @apply flex flex-col gap-5 border-l border-white/5 pl-6;
  }

  .day {
    @apply flex flex-col gap-1.5;
  }

  /* As the fields' labels */
  .label {
    @apply text-sm/5 font-medium text-slate-300;
  }

  .footer {
    @apply col-span-full mt-2 flex items-center justify-end gap-3;
  }

  /* Instead of the title's field */
  .synced {
    @apply flex items-start gap-4;
  }

  .synced-title {
    @apply mt-1 text-base/6 font-medium wrap-break-word text-white;
  }

  .hint {
    @apply mr-auto text-xs/5 text-slate-400;
  }
</style>
