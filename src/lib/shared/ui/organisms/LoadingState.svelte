<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import Icon from "../atoms/Icon.svelte";
import Spinner from "../atoms/Spinner.svelte";
import IconSpinner from "../icons/IconSpinner.svelte";

/** A screen that loads, or a part of it: `ErrorState` is for when it can't. */
type LoadingStateProps = Omit<
  HTMLAttributes<HTMLDivElement>,
  "class" | "style"
> & {
  /** What loads. */
  label?: string;
  /** `lg` is for a screen, in its middle. `sm` is for a list or a card, on a line. */
  size?: "sm" | "lg";
  /** For its placement only. */
  class?: ClassValue;
};
const {
  label = "Loading…",
  size = "lg",
  class: extraClass,
  ...rest
}: LoadingStateProps = $props();
</script>

<div role="status" {...rest} class={["loading", size, extraClass]}>
  {#if size === "sm"}
    <Spinner size="sm" />
  {:else}
    <!-- Nested, as both animations use a transform -->
    <span class="bounce">
      <Icon icon={IconSpinner} size="xl" tone="accent" spin />
    </span>
  {/if}
  <p class="label">{label}</p>
</div>

<style lang="postcss">
  @reference "../theme.css";

  .loading {
    @apply flex min-w-0 items-center text-body text-content-muted;
  }

  .sm {
    @apply gap-2 py-1;
  }

  .lg {
    @apply grow flex-col justify-center gap-4 self-stretch p-8 text-center;
    .label {
      @apply font-medium;
    }
  }

  .bounce {
    @apply inline-flex;
    animation: bounce-soft 1s ease-in-out infinite;
  }

  /* Slighter than Tailwind's `animate-bounce` */
  @keyframes bounce-soft {
    0%,
    100% {
      transform: translateY(0);
    }
    50% {
      transform: translateY(-15%);
    }
  }
</style>
