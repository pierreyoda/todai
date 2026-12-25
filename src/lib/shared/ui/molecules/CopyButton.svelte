<script lang="ts">
import type { ClassValue } from "svelte/elements";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import IconButton from "../atoms/IconButton.svelte";
import VisuallyHidden from "../atoms/VisuallyHidden.svelte";
import IconCheckCircle from "../icons/IconCheckCircle.svelte";
import IconDocumentDuplicate from "../icons/IconDocumentDuplicate.svelte";
import type { Size } from "../props";

/** Copies a short text to the clipboard, e.g. an ID shown next to it. Only an icon, a check for a moment once copied. */
type CopyButtonProps = {
  value: string;
  /** What it does, e.g. "Copy the address": tells the value by default. */
  label?: string;
  /** Sides of 24, 28, 36 and 44px. */
  size?: Size;
  disabled?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  value,
  label = `Copy ${value}`,
  size = "sm",
  disabled = false,
  class: extraClass,
}: CopyButtonProps = $props();

/** How long it tells that it's copied. */
const COPIED_MS = 1500;

/** What was just copied: not `value` anymore if it changed since. */
let copied = $state<string>();
let timer: ReturnType<typeof setTimeout> | undefined;
const isCopied = $derived(copied === value);

const copy = async () => {
  const copying = value;
  try {
    await navigator.clipboard.writeText(copying);
  } catch {
    toasts.show(`Could not copy ${copying}`, { tone: "error" });
    return;
  }
  copied = copying;
  clearTimeout(timer);
  timer = setTimeout(() => (copied = undefined), COPIED_MS);
};

$effect(() => () => clearTimeout(timer));
</script>

<span class={["copy", isCopied && "copied", extraClass]}>
  <IconButton
    icon={isCopied ? IconCheckCircle : IconDocumentDuplicate}
    {label}
    {size}
    {disabled}
    onclick={copy}
  />
  <VisuallyHidden role="status">{isCopied ? `Copied ${value}` : ""}</VisuallyHidden>
</span>

<style lang="postcss">
  @reference "../theme.css";

  .copy {
    @apply relative inline-flex shrink-0;
  }

  /* Its icon only: the button keeps its own states */
  .copied :global(button > *) {
    @apply text-success;
  }
</style>
