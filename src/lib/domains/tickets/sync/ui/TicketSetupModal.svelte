<script lang="ts">
import Modal from "#shared/ui/organisms/Modal.svelte";
import TicketSetup from "./TicketSetup.svelte";

/** Changes the database of the synced tickets, or its columns. To be mounted while shown only. */
type TicketSetupModalProps = {
  /** Bindable. */
  show: boolean;
};
let { show = $bindable() }: TicketSetupModalProps = $props();

const close = () => (show = false);
</script>

<Modal bind:show size="lg">
  {#snippet header()}
    Where are your tickets in Notion?
  {/snippet}
  <TicketSetup onDone={close} onCancel={close} />
</Modal>
