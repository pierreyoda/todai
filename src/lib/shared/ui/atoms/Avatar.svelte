<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { initials } from "../../utils/initials";
import { colorOf, type Hue, type Size, type Tone } from "../props";
import VisuallyHidden from "./VisuallyHidden.svelte";

/** A person, or a workspace: its picture, or else what its name starts with. */
type AvatarProps = Omit<HTMLAttributes<HTMLSpanElement>, "class" | "style"> & {
  /** `null` for nobody: an empty circle. */
  name: string | null;
  /** The address of its picture. */
  image?: string | null;
  /** A `circle` is for a person, with two initials if there's room, and a `square` for a workspace, with one. */
  shape?: "circle" | "square";
  /** Sides of 20, 24, 28 and 32px. */
  size?: Size;
  /** The color of the initials, for a `circle`: purple by default. It tells people apart, along with their initials. */
  hue?: Hue;
  /** The same, for a color with a meaning, e.g. the accent for the user: in place of `hue`. */
  tone?: Tone;
  /** For when nothing next to it tells who it is, e.g. "Assigned to Mona": also its tooltip. Decorative without it. */
  label?: string;
  /** Circled with the accent, e.g. the user among others. */
  highlighted?: boolean;
  /** In gray, while others stand out: its initials stay readable. */
  faded?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  name,
  image,
  shape = "circle",
  size = "sm",
  hue,
  tone,
  label,
  highlighted = false,
  faded = false,
  class: extraClass,
  ...rest
}: AvatarProps = $props();

/** The one that couldn't be loaded, e.g. without a network: the initials then take its place. */
let failed = $state<string>();

const letters = $derived(
  // The smallest has no room for two
  name === null
    ? ""
    : shape === "circle" && size !== "xs"
      ? initials(name)
      : ([...name.trim()][0] ?? "?"),
);
</script>

<span
  title={label}
  {...rest}
  style:--avatar-color={faded
    ? colorOf({ tone: "neutral" })
    : hue || tone
      ? colorOf({ hue, tone })
      : undefined}
  class={[
    "avatar",
    shape,
    size,
    name === null && "nobody",
    highlighted && !faded && "highlighted",
    extraClass,
  ]}
>
  {#if image && image !== failed}
    <img class="image" src={image} alt="" onerror={() => (failed = image)} />
  {:else}
    <span aria-hidden="true">{letters}</span>
  {/if}
  {#if label}
    <VisuallyHidden>{label}</VisuallyHidden>
  {/if}
</span>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then place it otherwise */
  @layer components {
    .avatar {
      @apply relative inline-grid shrink-0;
    }
  }

  .avatar {
    @apply place-items-center text-caption font-semibold uppercase select-none;
  }

  .xs {
    @apply size-5 rounded-md;
  }
  .sm {
    @apply size-6 rounded-md;
  }
  .md {
    @apply size-7 rounded-md;
  }
  .lg {
    @apply size-8 rounded-lg text-control;
  }

  .square {
    @apply bg-linear-to-br from-accent-solid to-accent-solid-hover text-content-on-solid;
  }

  .circle {
    --color: var(--avatar-color, var(--color-hue-purple));
    @apply rounded-full transition-colors duration-normal bg-(--color)/8 text-(--color) inset-ring inset-ring-(--color)/30;
    &.lg {
      @apply text-small;
    }
  }

  .nobody {
    @apply rounded-full border border-dashed border-content-muted bg-transparent inset-ring-0;
  }

  /* An outline rather than a shadow: it's over the picture too */
  .highlighted {
    outline: 2px solid var(--color-accent);
    outline-offset: -2px;
  }

  .image {
    @apply size-full object-cover;
    border-radius: inherit;
  }
</style>
