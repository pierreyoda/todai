<script lang="ts">
import type { ClassValue } from "svelte/elements";
import type { AutosaveStatus } from "../../utils/autosave.svelte";
import { formatFullDateTime, formatTime } from "../../utils/timestamps";
import Icon from "../atoms/Icon.svelte";
import IconCheckCircle from "../icons/IconCheckCircle.svelte";
import IconExclamationTriangle from "../icons/IconExclamationTriangle.svelte";

/** Where an `Autosave` is, in a few words: e.g. next to what it saves. */
type SaveStatusProps = {
  status: AutosaveStatus;
  /** When what's saved was last saved, if it was. */
  savedAt?: Date;
  /** For its placement only. */
  class?: ClassValue;
};
const { status, savedAt, class: extraClass }: SaveStatusProps = $props();
</script>

<!-- Not a live region: it changes at every pause while typing. Failures are announced by the page's banner. -->
<p class={["status", status === "error" && "error", extraClass]}>
  {#if status === "pending" || status === "saving"}
    Saving…
  {:else if status === "error"}
    <Icon icon={IconExclamationTriangle} />
    Not saved
  {:else if savedAt}
    <Icon icon={IconCheckCircle} />
    <span title={formatFullDateTime(savedAt)}>Saved · {formatTime(savedAt)}</span>
  {:else}
    Saves as you type
  {/if}
</p>

<style lang="postcss">
  @reference "../theme.css";

  .status {
    @apply flex items-center gap-1.5 text-small text-content-muted tabular-nums;
  }

  .error {
    @apply font-medium text-danger;
  }
</style>
