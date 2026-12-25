<script lang="ts">
import type { ModalProps } from "./Modal.svelte";
import Modal from "./Modal.svelte";

/** Details at the side of the window, over the screen they're about: otherwise as a `Modal`, with its props. */
type DrawerProps = Omit<ModalProps, "side"> & {
  side?: "left" | "right";
};
let {
  show = $bindable(),
  side = "right",
  children,
  ...rest
}: DrawerProps = $props();
</script>

<Modal bind:show {side} {...rest}>{@render children()}</Modal>
