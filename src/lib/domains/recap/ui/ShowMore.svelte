<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue } from "svelte/elements";
import Pressable from "#shared/ui/atoms/Pressable.svelte";
import Text from "#shared/ui/atoms/Text.svelte";

/** Shows what's left out of a list, then hides it again: discreet, as there can be several on each card. */
type ShowMoreProps = {
  /** Bindable. */
  open: boolean;
  /** For screen readers, if its words aren't enough. */
  label?: string;
  children: Snippet;
  /** For its placement only. */
  class?: ClassValue;
};
let {
  open = $bindable(),
  label,
  children,
  class: extraClass,
}: ShowMoreProps = $props();
</script>

<Pressable
  shape="pill"
  aria-expanded={open}
  aria-label={label}
  class={["min-h-6", extraClass]}
  onclick={() => (open = !open)}
>
  <Text as="span" size="small" level="muted">{@render children()}</Text>
</Pressable>
