<script lang="ts">
import Text from "../atoms/Text.svelte";
import InlineMessage from "../molecules/InlineMessage.svelte";
import ConfirmDialog from "./ConfirmDialog.svelte";

/** Asked before leaving something whose latest changes couldn't be saved. */
type UnsavedLeaveModalProps = {
  /** Bindable. Closing it otherwise than by leaving means staying. */
  show: boolean;
  /** What isn't saved, starting a sentence: e.g. "Today's note", or "The note of Saturday, October 10, 2026". */
  name: string;
  /** How it's left: by going elsewhere (e.g. another page), or by closing what it's edited in (e.g. a modal). */
  leaving?: "leave" | "close";
  /** Why it couldn't be saved. */
  error: unknown;
  onLeave: () => void;
};
let {
  show = $bindable(),
  name,
  leaving = "leave",
  error,
  onLeave,
}: UnsavedLeaveModalProps = $props();

const WORDING = {
  leave: { now: "leaving now", button: "Leave anyway" },
  close: { now: "closing now", button: "Close anyway" },
};
const wording = $derived(WORDING[leaving]);

const message = $derived(
  typeof error === "string"
    ? error
    : error instanceof Error
      ? error.message
      : undefined,
);
</script>

<ConfirmDialog
  bind:show
  title="{name} isn't saved"
  tone="danger"
  cancelLabel="Stay"
  confirmLabel={wording.button}
  onConfirm={onLeave}
>
  <Text>
    Its latest changes couldn't be saved: {wording.now} loses them. Stay to try
    again, or to copy them elsewhere first.
  </Text>
  {#if message}
    <InlineMessage tone="danger">{message}</InlineMessage>
  {/if}
</ConfirmDialog>
