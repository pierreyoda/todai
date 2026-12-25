<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Content } from "../props";

/** The instructions of a setup, one after the other. */
type StepsProps = Omit<HTMLAttributes<HTMLElement>, "class" | "style"> & {
  /** Some markup for those with a link or a command. */
  items: readonly Content[];
  /** Whether their order matters: with their numbers. */
  numbered?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  items,
  numbered = true,
  class: extraClass,
  ...rest
}: StepsProps = $props();
</script>

<!-- `role`, as WebKit forgets that it's a list without the marks of the browser -->
<svelte:element
  this={numbered ? "ol" : "ul"}
  role="list"
  {...rest}
  class={["steps", extraClass]}
>
  {#each items as item, index (index)}
    <li>
      <span class={["mark", numbered && "number"]} aria-hidden="true">
        {#if numbered}{index + 1}{/if}
      </span>
      <div class="content">
        {#if typeof item === "string"}{item}{:else}{@render item()}{/if}
      </div>
    </li>
  {/each}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  .steps {
    @apply flex min-w-0 flex-col gap-2 text-body;
  }

  li {
    @apply flex items-start gap-2.5;
  }

  .mark {
    @apply mt-2 mr-1 ml-1.5 size-1.5 shrink-0 rounded-full bg-content-muted;
  }

  .number {
    @apply m-0 inline-flex size-5 items-center justify-center bg-fill-strong text-caption font-semibold text-content-strong tabular-nums;
  }

  .content {
    @apply min-w-0 flex-1 wrap-anywhere text-content;
  }
</style>
