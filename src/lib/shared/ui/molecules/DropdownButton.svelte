<script lang="ts">
import type { ButtonProps } from "../atoms/Button.svelte";
import Button from "../atoms/Button.svelte";
import DropdownTrigger from "./DropdownTrigger.svelte";

/** Same props as `Button`: clicking it toggles the menu. */
type DropdownButtonProps = Omit<ButtonProps, "onclick" | "ref" | "href">;
const { size = "xs", ...props }: DropdownButtonProps = $props();
</script>

<DropdownTrigger>
  {#snippet children(trigger)}
    <Button {size} {...props} {...trigger} />
  {/snippet}
</DropdownTrigger>
