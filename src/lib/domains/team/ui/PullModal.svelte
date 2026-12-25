<script lang="ts">
import { onMount } from "svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import IconSpinner from "#shared/ui/icons/IconSpinner.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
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

<Modal bind:show onCloseRequest={() => !pull.isPending}>
  {#snippet header()}
    Pull
  {/snippet}
  {#if pull.isError}
    <ErrorBanner
      title="Could not pull your team's changes"
      error={pull.error}
      hint="Nothing changed in this workspace."
    />
  {:else}
    <p class="pending" role="status">
      <IconSpinner class="size-5 animate-spin" />
      Getting your team's changes…
    </p>
  {/if}
  {#snippet actions()}
    {#if pull.isError}
      <Button variant="ghost" onclick={() => (show = false)}>Close</Button>
      <Button onclick={() => pull.mutate()}>Try again</Button>
    {/if}
  {/snippet}
</Modal>

<style lang="postcss">
  @reference "tailwindcss";

  .pending {
    @apply flex items-center gap-3 py-2 text-sm/6 text-slate-300;
  }
</style>
