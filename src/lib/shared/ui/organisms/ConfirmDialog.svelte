<script lang="ts" module>
import type { Snippet } from "svelte";

export type ConfirmDialogProps = {
  /** Bindable. The parent closes it once it's done. */
  show: boolean;
  /** The question. */
  title: string;
  /** `danger` is for what can't be undone: the focus then goes to its cancel button. */
  tone?: "neutral" | "danger";
  confirmLabel?: string;
  cancelLabel?: string;
  /** It can't be confirmed yet, e.g. until what it does is known. */
  disabled?: boolean;
  /** While it's done: it can't be closed, nor confirmed again. */
  pending?: boolean;
  onConfirm: () => void;
  /** What it does, or what went wrong. */
  children?: Snippet;
};
</script>

<script lang="ts">
  import Button from "../atoms/Button.svelte";
  import Modal from "./Modal.svelte";

  /** A question before an important action. */
  let {
    show = $bindable(),
    title,
    tone = "neutral",
    confirmLabel = "Confirm",
    cancelLabel = "Cancel",
    disabled = false,
    pending = false,
    onConfirm,
    children,
  }: ConfirmDialogProps = $props();

  const contentId = $props.id();
</script>

<Modal
  bind:show
  {title}
  size="sm"
  role="alertdialog"
  aria-describedby={children ? contentId : undefined}
  onCloseRequest={() => !pending}
>
  {#if children}
    <div id={contentId} class="content">{@render children()}</div>
  {/if}
  {#snippet actions()}
    <!-- svelte-ignore a11y_autofocus: where the keyboard starts in a dialog, rather than on its close button -->
    <Button
      variant="secondary"
      autofocus={tone === "danger"}
      disabled={pending}
      onclick={() => (show = false)}
    >
      {cancelLabel}
    </Button>
    <!-- svelte-ignore a11y_autofocus: likewise -->
    <Button
      variant={tone === "danger" ? "danger" : "primary"}
      autofocus={tone !== "danger"}
      {disabled}
      {pending}
      onclick={onConfirm}
    >
      {confirmLabel}
    </Button>
  {/snippet}
</Modal>

<style lang="postcss">
  @reference "../theme.css";

  .content {
    @apply flex flex-col gap-3;
  }
</style>
