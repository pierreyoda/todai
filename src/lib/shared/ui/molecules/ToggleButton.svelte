<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLButtonAttributes } from "svelte/elements";
import type { IconComponent, Size } from "../props";

/** The native attributes go to its button. */
export type ToggleButtonProps = Omit<
  HTMLButtonAttributes,
  "class" | "style" | "aria-pressed"
> & {
  /** What it turns on: the same whether it's on or not. */
  children: Snippet;
  /** Bindable. */
  pressed?: boolean;
  onToggle?: (pressed: boolean) => void;
  icon?: IconComponent;
  /** Heights of 24, 28, 36 and 44px. */
  size?: Size;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLButtonElement;
};
</script>

<script lang="ts">
  import Icon from "../atoms/Icon.svelte";

  /** An option of a toolbar, on or off: `IconButton` has `pressed` for those with only an icon. */
  let {
    children,
    pressed = $bindable(false),
    onToggle,
    icon,
    size = "md",
    onclick,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: ToggleButtonProps = $props();
</script>

<button
  bind:this={ref}
  type="button"
  {...rest}
  class={["toggle", size, extraClass]}
  aria-pressed={pressed}
  onclick={(event) => {
    pressed = !pressed;
    onToggle?.(pressed);
    onclick?.(event);
  }}
>
  {#if icon}
    <span class="icon"><Icon {icon} size={size === "lg" ? "md" : "sm"} /></span>
  {/if}
  {@render children()}
</button>

<style lang="postcss">
  @reference "../theme.css";

  .toggle {
    @apply inline-flex shrink-0 cursor-pointer items-center justify-center gap-1.5 border border-line font-medium whitespace-nowrap text-content select-none focus-ring;
    @apply transition-colors duration-fast;
    @apply disabled:cursor-not-allowed disabled:opacity-50;

    &:enabled:hover {
      @apply border-line-strong bg-fill text-content-strong;
    }

    &[aria-pressed="true"] {
      @apply border-line-strong bg-fill-strong text-content-strong;
      .icon {
        @apply text-accent;
      }
    }
  }

  .xs {
    @apply h-6 rounded-md px-2 text-small;
  }
  .sm {
    @apply h-7 rounded-md px-2.5 text-body;
  }
  .md {
    @apply h-9 rounded-lg px-3 text-control;
  }
  .lg {
    @apply h-11 rounded-lg px-4 text-control;
  }

  .icon {
    @apply inline-flex text-content-muted;
  }
</style>
