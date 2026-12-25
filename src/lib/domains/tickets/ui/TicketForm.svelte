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
  import { calendar, type Day, dateToTodaiDate, isTodaiDate } from "#core/time";
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
  import FieldText from "#shared/ui/molecules/FieldText.svelte";
  import IconArrowTopRightOnSquare from "#shared/ui/icons/IconArrowTopRightOnSquare.svelte";
  import FieldDate from "#shared/ui/organisms/FieldDate.svelte";
  import Inline from "#shared/ui/wrappers/Inline.svelte";
  import SplitPane from "#shared/ui/wrappers/SplitPane.svelte";
  import Stack from "#shared/ui/wrappers/Stack.svelte";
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

  let editedDay = $state<string | null>(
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

{#snippet properties()}
  <FieldCheckbox
    label="Completed"
    bind:checked={editedCompleted}
    disabled={!!synced}
    title={synced && STATUS_FROM_NOTION}
  />
  <FieldCheckbox tone="danger" label="Urgent" bind:checked={editedUrgent} />
  <FieldDate
    label="Day"
    {calendar}
    bind:value={editedDay}
    placeholder="No day"
    clearable
    clearLabel="Remove the day"
  />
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
  <TicketAssigneeField bind:assignee={editedAssignee} />
  <TicketTagsEditor bind:tagIds={editedTagIds} />
{/snippet}

{#if main}
  <SplitPane aside="end" gap="xl" divided>
    {#snippet start()}
      <Stack gap="lg" class="h-full">
        {#if synced}
          <Inline gap="lg" align="start">
            <Stack gap="xs" class="flex-1">
              <Text size="control" level="strong" weight="medium">Title</Text>
              <Text size="control" level="strong" weight="medium">{editedTitle}</Text>
              <Text size="small" level="muted">
                {synced.isSprintLocked
                  ? "Its title, status, sprint and chantier come from Notion"
                  : "Its title, status and chantier come from Notion"}
              </Text>
            </Stack>
            {#if synced.onOpen}
              <Button
                variant="secondary"
                size="sm"
                icon={IconArrowTopRightOnSquare}
                onclick={synced.onOpen}
              >
                Open in Notion
              </Button>
            {/if}
          </Inline>
        {:else}
          <FieldText bind:value={editedTitle} label="Title" />
        {/if}
        {@render fields?.()}
        {@render main()}
      </Stack>
    {/snippet}
    {#snippet end()}
      <Stack gap="lg">{@render properties()}</Stack>
    {/snippet}
  </SplitPane>
  <Inline gap="md" justify="end" class="mt-2 shrink-0">
    {#if hint}
      <Text size="small" level="muted" class="mr-auto">{hint}</Text>
    {/if}
    {@render submitButton()}
  </Inline>
{:else}
  <Stack gap="lg">
    <FieldText bind:value={editedTitle} label="Title" />
    {@render properties()}
    {@render fields?.()}
    {@render submitButton()}
  </Stack>
{/if}
