<script lang="ts">
import type { ClassValue, HTMLButtonAttributes } from "svelte/elements";
import Avatar from "../atoms/Avatar.svelte";
import { percentOf } from "../atoms/progress";
import { colorOf, type Hue, type Tone } from "../props";

/** Someone to choose, with how far their work is around them. The native attributes go to its button. */
type PersonToggleProps = Omit<
  HTMLButtonAttributes,
  "class" | "style" | "name" | "type" | "value" | "aria-pressed" | "children"
> & {
  /** For their initials: `null` for nobody in particular. */
  name: string | null;
  /** Under them, e.g. their first name. */
  label: string;
  /** Under the label, e.g. "2 / 5". */
  detail: string;
  /** From 0 to 100. */
  value: number;
  hue?: Hue;
  tone?: Tone;
  /** Circled, e.g. the user among others. */
  highlighted?: boolean;
  /** In place of the initials, for nobody in particular: e.g. "?". */
  sign?: string;
  pressed: boolean;
  /** While others are pressed. */
  faded?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  name,
  label,
  detail,
  value,
  hue,
  tone,
  highlighted,
  sign,
  pressed,
  faded = false,
  class: extraClass,
  ...rest
}: PersonToggleProps = $props();

const length = $derived(percentOf(value, 100));
</script>

<!-- Its button covers it whole: beside the initials, which aren't a part of its name -->
<div
  class={["toggle", pressed && "pressed", faded && "faded", extraClass]}
  style:--ring-color={colorOf(name === null ? {} : { hue, tone })}
>
  <span class="face" aria-hidden="true">
    <svg class="gauge" viewBox="0 0 44 44">
      <circle class="track" cx="22" cy="22" r="20" />
      {#if length > 0}
        <circle
          class="arc"
          cx="22"
          cy="22"
          r="20"
          pathLength="100"
          stroke-dasharray={`${length} 100`}
        />
      {/if}
    </svg>
    <Avatar {name} size="lg" {hue} {tone} {highlighted} {faded} />
    {#if name === null && sign}
      <span class="sign">{sign}</span>
    {/if}
  </span>
  <button type="button" {...rest} aria-pressed={pressed} class="main">
    <span class="label">{label}</span>
    <span class="detail">{detail}</span>
  </button>
</div>

<style lang="postcss">
  @reference "../theme.css";

  .toggle {
    @apply relative flex max-w-28 min-w-19 shrink-0 flex-col items-center rounded-lg border border-transparent px-1 pt-1.5 pb-1 transition-[background-color,border-color] duration-normal;
    &:hover {
      @apply bg-fill;
    }
  }
  .toggle:has(> .main:focus-visible) {
    outline: 2px solid var(--color-focus);
    outline-offset: -2px;
  }
  .main {
    @apply flex max-w-full cursor-pointer flex-col items-center outline-none;
    &::after {
      @apply absolute inset-0 content-[""];
    }
  }
  .pressed,
  .pressed:hover {
    @apply border-line-strong bg-fill-strong;
  }

  .face {
    @apply relative mb-1 grid size-11 place-items-center transition-[scale] duration-slow ease-spring;
    .pressed & {
      scale: 1.06;
    }
  }

  /* From the top */
  .gauge {
    @apply absolute inset-0 size-full -rotate-90;
  }
  .track,
  .arc {
    fill: none;
    stroke-width: 2.5;
  }
  .track {
    stroke: var(--color-line);
  }
  .arc {
    @apply transition-[stroke-dasharray,opacity] duration-slow;
    .faded & {
      @apply opacity-45;
    }
    stroke: var(--ring-color);
    stroke-linecap: round;
  }

  .sign {
    @apply absolute text-control font-semibold text-content-muted;
  }

  .label {
    @apply max-w-full truncate text-small font-medium text-content;
    .pressed & {
      @apply text-content-strong;
    }
  }
  .detail {
    @apply text-caption text-content-muted tabular-nums;
  }
</style>
