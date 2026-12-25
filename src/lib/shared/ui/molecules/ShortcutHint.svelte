<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import Kbd from "../atoms/Kbd.svelte";

/** A shortcut, with what it does. */
type ShortcutHintProps = Omit<
  HTMLAttributes<HTMLSpanElement>,
  "class" | "style"
> & {
  /** What it does, e.g. "bold". */
  label: string;
  /** Pressed together, e.g. "⌘B": as a list, those to press one after the other. */
  keys: string | readonly string[];
  /** For its placement only. */
  class?: ClassValue;
};
const { label, keys, class: extraClass, ...rest }: ShortcutHintProps = $props();
</script>

<span {...rest} class={["hint", extraClass]}>
  <Kbd {keys} />
  {label}
</span>

<style lang="postcss">
  @reference "../theme.css";

  .hint {
    @apply inline-flex items-center gap-1.5 text-small whitespace-nowrap text-content-muted;
  }
</style>
