<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { calendar, type Day, dateToTodaiDate, formatWeek } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import FieldTextArea from "#shared/ui/molecules/FieldTextArea.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import FieldDate from "#shared/ui/organisms/FieldDate.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import {
  createDeleteGroupMutation,
  createSaveSprintMutation,
} from "../api/mutations";
import { sprintsQueryOptions } from "../api/queries";
import { endAfterMove, suggestSprint } from "../model/sprints";
import type { Sprint } from "../model/types";

/** Creates a sprint, or edits one. To be mounted while shown only: its fields are set once. */
type SprintUpsertModalProps = {
  /** Bindable. */
  show: boolean;
  existing?: Sprint;
  onDeleted?: () => void;
};
let {
  show = $bindable(),
  existing,
  onDeleted,
}: SprintUpsertModalProps = $props();

const sprints = createQuery(() => sprintsQueryOptions);

// svelte-ignore state_referenced_locally: edited here, then saved
const initial =
  existing ?? suggestSprint(sprints.data ?? [], dateToTodaiDate(new Date()));
let name = $state(initial.name);
let goal = $state(initial.goal ?? "");
let startDay = $state<Day>(initial.startDay);
let endDay = $state<Day>(initial.endDay);

/** Whether its name and its days come from Notion. */
const isLinked = $derived(!!existing?.notion);
/** Notion would give it again otherwise. */
const canDelete = $derived(!!existing && !existing.notion?.isAvailable);
const reversed = $derived(endDay < startDay);
const valid = $derived(name.trim().length > 0 && !reversed);

/** Moved along with its start, a sprint stays as long. */
const setStart = (day: Day | null) => {
  if (!day) return;
  endDay = endAfterMove({ startDay, endDay }, day);
  startDay = day;
};

const save = createSaveSprintMutation({ onSuccess: () => (show = false) });
const remove = createDeleteGroupMutation("sprint", {
  onSuccess: () => {
    show = false;
    onDeleted?.();
  },
});
const error = $derived(save.error ?? remove.error);

const submit = () => {
  if (!valid || save.isPending) return;
  save.mutate({
    id: existing?.id,
    fields: { name, goal, startDay, endDay },
  });
};
</script>

<Modal
  title={existing ? `Edit ${existing.name}` : "Create a sprint"}
  bind:show
  onSubmit={submit}
>
  {#if isLinked}
    <Card padding="md" gap="none">
      <Text level="strong" weight="medium">
        {name}
        <Text as="span" weight="regular" tabular class="ml-1">
          {formatWeek({ start: startDay, end: endDay })}
        </Text>
      </Text>
      <Text size="small" level="muted">
        Its name and its days come from Notion
      </Text>
    </Card>
  {:else}
    <FieldText bind:value={name} label="Name" autocomplete="off" />
  {/if}
  <FieldTextArea
    bind:value={goal}
    label="Goal"
    placeholder="What it should achieve, if you like"
    rows={2}
  />
  {#if !isLinked}
    <div class="grid grid-cols-2 gap-4">
      <FieldDate
        bind:value={() => startDay, setStart}
        label="First day"
        {calendar}
      />
      <FieldDate
        bind:value={() => endDay, (day) => day && (endDay = day)}
        label="Last day"
        {calendar}
      />
    </div>
  {/if}
  {#if reversed}
    <InlineMessage tone="danger" variant="plain">
      The sprint ends before it starts: pick a last day on or after its first
      one.
    </InlineMessage>
  {/if}
  {#if canDelete}
    <Text size="small" level="muted">
      Deleting it keeps its tickets, without a sprint.
    </Text>
  {/if}
  {#if error}
    <ErrorBanner
      title={remove.error ? "Could not delete the sprint" : "Could not save the sprint"}
      {error}
    />
  {/if}
  {#snippet actions()}
    {#if existing && canDelete}
      <ConfirmButton
        variant="danger"
        class="mr-auto"
        disabled={remove.isPending}
        onclick={() => remove.mutate(existing.id)}
      >
        Delete
      </ConfirmButton>
    {/if}
    <Button type="submit" disabled={!valid} pending={save.isPending}>
      {existing ? "Update" : "Create"}
    </Button>
  {/snippet}
</Modal>
