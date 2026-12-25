<script lang="ts">
import { onMount } from "svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { createPullMutation } from "../api/mutations";
import { describePull } from "../model/changes";
import { syncWindows } from "../state/syncWindows.svelte";

/** Pulls once shown, then closes, or gives way to the conflicts. It holds the user off editing what a pull changes. */
type PullModalProps = {
  show: boolean;
};
let { show = $bindable() }: PullModalProps = $props();

const pull = createPullMutation({
  onSuccess: (outcome) => {
    if (outcome.conflicts > 0) {
      syncWindows.open("conflicts");
      return;
    }
    toasts.show(describePull(outcome));
    show = false;
  },
});
onMount(() => pull.mutate());
</script>

{#snippet actions()}
  <Button variant="ghost" onclick={() => (show = false)}>Close</Button>
  <Button onclick={() => pull.mutate()}>Try again</Button>
{/snippet}

<Modal
  title="Pull"
  bind:show
  onCloseRequest={() => !pull.isPending}
  actions={pull.isError ? actions : undefined}
>
  {#if pull.isError}
    <ErrorBanner
      title="Could not pull your team's changes"
      error={pull.error}
      hint="Nothing changed in this workspace."
    />
  {:else}
    <LoadingState size="sm" label="Getting your team's changes…" />
  {/if}
</Modal>
