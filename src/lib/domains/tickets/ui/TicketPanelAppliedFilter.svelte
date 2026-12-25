<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue } from "svelte/elements";

import Button from "#shared/ui/atoms/Button.svelte";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";

type TicketPanelAppliedFilterProps = {
  children: Snippet;
  onDismiss: () => void;
  class?: ClassValue;
};
const {
  children,
  onDismiss,
  class: extraClass,
}: TicketPanelAppliedFilterProps = $props();
</script>

<div class={["container", extraClass]}>
  <Button
    variant="ghost"
    size="xs"
    class="text-gray-700 hover:text-gray-500"
    onclick={onDismiss}
  >
    <IconXMark />
  </Button>
  {@render children()}
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .container {
    @apply flex items-center gap-0.5 pr-2.5;
    @apply rounded-lg bg-gray-900;
  }
</style>
