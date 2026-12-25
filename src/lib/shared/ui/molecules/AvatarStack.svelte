<script lang="ts">
import type { ClassValue } from "svelte/elements";
import Avatar from "../atoms/Avatar.svelte";
import VisuallyHidden from "../atoms/VisuallyHidden.svelte";
import type { Hue, Tone } from "../props";

/** A few people, one over the other: the first ones, then how many others there are. */
type AvatarStackProps = {
  people: readonly {
    name: string;
    hue?: Hue;
    tone?: Tone;
    highlighted?: boolean;
    /** Whether they give way to the others. */
    faded?: boolean;
  }[];
  max?: number;
  /** For its placement only. */
  class?: ClassValue;
};
const { people, max = 4, class: extraClass }: AvatarStackProps = $props();

const names = $derived(people.map(({ name }) => name).join(", "));
const others = $derived(people.length - max);
</script>

{#if people.length > 0}
  <span class={["stack", extraClass]} title={names}>
    {#each people.slice(0, max) as person, i (i)}
      <span class="item" aria-hidden="true"><Avatar {...person} /></span>
    {/each}
    {#if others > 0}
      <span class="others" aria-hidden="true">+{others}</span>
    {/if}
    <VisuallyHidden>{names}</VisuallyHidden>
  </span>
{/if}

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then place it otherwise */
  @layer components {
    .stack {
      @apply inline-flex shrink-0 items-center;
    }
  }

  /* Opaque, for the one under it not to be seen through */
  .item {
    @apply inline-flex rounded-full bg-surface-page ring-2 ring-surface-page;
    &:not(:first-child) {
      @apply -ml-1;
    }
  }
  .others {
    @apply ml-1.5 text-small text-content-muted tabular-nums;
  }
</style>
