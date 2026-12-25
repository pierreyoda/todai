<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAnchorAttributes } from "svelte/elements";

/** A link in a text, or near one: `Button` and `Pressable` also accept an `href`. */
type LinkProps = Omit<HTMLAnchorAttributes, "class" | "href" | "style"> & {
  children: Snippet;
  href: string;
  /** Opens in the browser of the system. */
  external?: boolean;
  /** `neutral` has the color of its text, until it's pointed. */
  tone?: "accent" | "neutral";
  /** That of its text by default. */
  size?: "caption" | "small" | "body" | "control";
  truncate?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLAnchorElement;
};
let {
  children,
  external = false,
  tone = "accent",
  size,
  truncate = false,
  class: extraClass,
  ref = $bindable(),
  ...rest
}: LinkProps = $props();
</script>

<a
  bind:this={ref}
  target={external ? "_blank" : undefined}
  rel={external ? "noreferrer" : undefined}
  {...rest}
  class={["anchor", tone, size, truncate && "truncated", extraClass]}
>
  {@render children()}
</a>

<style lang="postcss">
  @reference "../theme.css";

  .anchor {
    @apply rounded-sm focus-ring;
    @apply transition-colors duration-fast;
  }

  .accent {
    @apply link-text;
  }

  .neutral {
    @apply underline-offset-2 hover:text-content-strong hover:underline;
  }

  .caption {
    @apply text-caption;
  }
  .small {
    @apply text-small;
  }
  .body {
    @apply text-body;
  }
  .control {
    @apply text-control;
  }

  /* Its own box, for its text to be cut within that of a paragraph */
  .truncated {
    @apply inline-block max-w-full min-w-0 truncate align-bottom;
  }
</style>
