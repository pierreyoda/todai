<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { DatePicker, type Day, dateToTodaiDate, formatWeek } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import FieldTextArea from "#shared/ui/molecules/FieldTextArea.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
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
const reversed = $derived(endDay < startDay);
const valid = $derived(name.trim().length > 0 && !reversed);

/** Moved along with its start, a sprint stays as long. */
const setStart = (day: Day | null | undefined) => {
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

const onsubmit = (event: SubmitEvent) => {
  event.preventDefault();
  if (!valid || save.isPending) return;
  save.mutate({
    id: existing?.id,
    fields: { name, goal, startDay, endDay },
  });
};
</script>

<Modal bind:show>
  {#snippet header()}
    {existing ? `Edit ${existing.name}` : "Create a sprint"}
  {/snippet}
  <form class="form" {onsubmit}>
    {#if isLinked}
      <div class="linked">
        <p class="font-medium text-white">
          {name}
          <span class="ml-2 font-normal text-slate-300">
            {formatWeek({ start: startDay, end: endDay })}
          </span>
        </p>
        <p class="text-[13px]/5 text-slate-400">
          Its name and its days come from Notion
        </p>
      </div>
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
    <div class="days">
      <div class="day">
        <span class="label">First day</span>
        <DatePicker bind:day={() => startDay, setStart} label="First day" />
      </div>
      <div class="day">
        <span class="label">Last day</span>
        <DatePicker
          bind:day={() => endDay, (day) => day && (endDay = day)}
          label="Last day"
        />
      </div>
    </div>
    {/if}
    {#if reversed}
      <p class="error" role="alert">
        The sprint ends before it starts: pick a last day on or after its first
        one.
      </p>
    {/if}
    {#if error}
      <ErrorBanner
        title={remove.error ? "Could not delete the sprint" : "Could not save the sprint"}
        {error}
      />
    {/if}
    <Button type="submit" disabled={!valid || save.isPending}>
      {existing ? "Update" : "Create"}
    </Button>
    <!-- Notion would give it again -->
    {#if existing && !existing.notion?.isAvailable}
      <ConfirmButton
        variant="danger"
        disabled={remove.isPending}
        onclick={() => remove.mutate(existing.id)}
      >
        Delete
      </ConfirmButton>
      <p class="hint">Deleting it keeps its tickets, without a sprint.</p>
    {/if}
  </form>
</Modal>

<style lang="postcss">
  @reference "tailwindcss";

  .form {
    @apply flex flex-col gap-4;
  }

  .linked {
    @apply rounded-lg bg-white/3 px-3.5 py-2.5 text-sm/6 ring-1 ring-white/10;
  }

  .days {
    @apply grid grid-cols-2 gap-4;
  }

  .day {
    @apply flex flex-col gap-1.5;
  }

  /* As the fields' labels */
  .label {
    @apply text-sm font-medium text-slate-300;
  }

  .error {
    @apply text-sm text-red-400;
  }

  .hint {
    @apply -mt-2 text-center text-xs/5 text-slate-400;
  }
</style>
