<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
import type { Day } from "../days";
import { formatShortDay } from "../days";
import DatePickerModal from "./DatePickerModal.svelte";

/** A button showing the selected `day`, which opens a month calendar in a modal to pick another one. */
type DayPickerProps = {
  /** Bindable: the picked day, `null` until one is. */
  day?: Day | null;
  /** Title of the modal, also shown by the button when `day` is `null`, unless `emptyLabel` is set. */
  label?: string;
  emptyLabel?: string;
  disabled?: boolean;
  class?: string;
};
let {
  day = $bindable(null),
  label,
  emptyLabel = label,
  disabled = false,
  class: extraClass,
}: DayPickerProps = $props();

let show = $state(false);
</script>

<Button
  variant="secondary"
  {disabled}
  aria-haspopup="dialog"
  onclick={() => (show = true)}
  class={extraClass}
>
  <IconCalendar class="self-center" />
  {day ? formatShortDay(day) : emptyLabel}
</Button>
<DatePickerModal bind:show {day} {label} onPick={(picked) => (day = picked)} />
