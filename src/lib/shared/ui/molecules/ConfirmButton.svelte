<script lang="ts">
import type { ButtonProps } from "../atoms/Button.svelte";
import Button from "../atoms/Button.svelte";
import VisuallyHidden from "../atoms/VisuallyHidden.svelte";

/** A `Button` whose action needs a second click. Leaving it, or Escape, gives up. */
type ConfirmButtonProps = ButtonProps & {
  /** What it shows until the second click. */
  confirmLabel?: string;
};
let {
  children,
  confirmLabel = "Confirm",
  onclick,
  onblur,
  onkeydown,
  "aria-label": label,
  ref = $bindable(),
  ...rest
}: ConfirmButtonProps = $props();

let isAsking = $state(false);
</script>

<Button
  {...rest}
  bind:ref
  aria-label={isAsking && label ? `${confirmLabel}: ${label}` : label}
  onclick={(event) => {
    if (isAsking) {
      isAsking = false;
      onclick?.(event);
    } else isAsking = true;
  }}
  onblur={(event) => {
    isAsking = false;
    onblur?.(event);
  }}
  onkeydown={(event) => {
    if (isAsking && event.key === "Escape" && !event.isComposing) {
      // Only gives up: what it's in, e.g. a modal, stays open
      event.preventDefault();
      event.stopPropagation();
      isAsking = false;
    }
    // Held down, Enter would confirm at once
    if (event.repeat && event.key === "Enter") event.preventDefault();
    onkeydown?.(event);
  }}
>
  {#if isAsking}
    {confirmLabel}
  {:else}
    {@render children?.()}
  {/if}
</Button>
<!-- Screen readers don't say that the name of the focused button changed -->
<VisuallyHidden role="status">
  {isAsking ? `${confirmLabel}?` : ""}
</VisuallyHidden>
