<script lang="ts" module>
import type { ClassValue, HTMLButtonAttributes } from "svelte/elements";

/** The native attributes go to its button. */
export type SwitchProps = Omit<
  HTMLButtonAttributes,
  | "class"
  | "style"
  | "children"
  | "type"
  | "role"
  | "aria-checked"
  | "onclick"
  | "value"
> & {
  checked: boolean;
  size?: "sm" | "md";
  /** While the change asked for is in progress. */
  pending?: boolean;
  /** Called when the user asks for a change: `checked` only follows its owner, e.g. once confirmed. */
  onToggle: (checked: boolean) => void;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner button. */
  ref?: HTMLButtonElement;
};
</script>

<script lang="ts">
  import IconSpinner from "../icons/IconSpinner.svelte";
  import Icon from "./Icon.svelte";

  /** What applies at once, without a visible label: prefer `FieldSwitch`. */
  let {
    checked,
    size = "md",
    pending = false,
    onToggle,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: SwitchProps = $props();
</script>

<button
  {...rest}
  bind:this={ref}
  type="button"
  role="switch"
  aria-checked={checked}
  aria-busy={pending || undefined}
  aria-disabled={pending || undefined}
  class={["switch", size, extraClass]}
  onclick={() => !pending && onToggle(!checked)}
>
  <span class="track">
    <span class="thumb">
      {#if pending}<Icon icon={IconSpinner} size="xs" spin />{/if}
    </span>
  </span>
</button>

<style lang="postcss">
  @reference "../theme.css";

  /* As high as the smallest target */
  .switch {
    @apply inline-flex h-6 shrink-0 cursor-pointer items-center rounded-full focus-ring;
    @apply disabled:cursor-not-allowed disabled:opacity-50;
    &[aria-busy="true"] {
      @apply cursor-progress;
    }
  }

  .track {
    @apply flex h-5 w-9 items-center rounded-full border border-content-muted bg-fill-strong px-0.5 transition-colors duration-fast;
    .sm & {
      @apply h-4 w-7;
    }
    .switch:enabled:hover & {
      @apply border-content-strong;
    }
    .switch[aria-checked="true"] & {
      @apply border-accent-solid bg-accent-solid;
    }
    .switch[aria-checked="true"]:enabled:hover & {
      @apply border-accent-solid-hover bg-accent-solid-hover;
    }
  }

  .thumb {
    @apply flex size-3.5 items-center justify-center rounded-full bg-content-muted text-surface-raised transition duration-fast;
    .sm & {
      @apply size-2.5;
    }
    .switch[aria-checked="true"] & {
      @apply translate-x-4 bg-content-on-solid text-accent-solid;
    }
    .switch.sm[aria-checked="true"] & {
      @apply translate-x-3;
    }
  }
</style>
