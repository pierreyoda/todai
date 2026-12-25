<script lang="ts">
import { untrack } from "svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import Calendar from "#shared/ui/organisms/Calendar.svelte";
import { CalendarView } from "#shared/ui/organisms/calendarView.svelte.ts";
import Modal from "#shared/ui/organisms/Modal.svelte";
import { calendar } from "../calendar";
import type { Day } from "../days";

/** A month calendar in a modal, to pick a day: see `DatePicker` for a button opening it. */
type DatePickerModalProps = {
  /** Bindable: whether it's shown. Closed once a day is picked. */
  show: boolean;
  /** The selected day, if any: focused when opened, rather than today. */
  day?: Day | null;
  /** Title of the modal. */
  label?: string;
  onPick: (day: Day) => void;
};
let {
  show = $bindable(),
  day = null,
  label = "Pick a day",
  onPick,
}: DatePickerModalProps = $props();

// svelte-ignore state_referenced_locally: each opening shows the selected day again
const view = new CalendarView(() => calendar, day);
// Before its calendar is rendered. Also updates today: it may be opened after midnight.
$effect.pre(() => {
  if (show) untrack(() => view.show(day));
});

const pick = (pickedDay: Day) => {
  show = false;
  onPick(pickedDay);
};
</script>

<Modal title={label} size="sm" bind:show>
  <!-- Only while shown: the modal gives the focus to the day that has `autofocus` when it opens -->
  {#if show}
    <Calendar
      {...view.attributes}
      selected={day}
      onSelect={pick}
      autofocus
      class="self-center"
    />
  {/if}
  {#snippet actions()}
    <Button variant="secondary" onclick={() => pick(view.today)}>Today</Button>
  {/snippet}
</Modal>
