<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import IconRectangleStack from "#shared/ui/icons/IconRectangleStack.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import {
  createDeleteGroupMutation,
  createDismissAddedChantiersMutation,
  createKeepAddedChantiersMutation,
  createLinkChantierMutation,
} from "../api/mutations";
import type { Chantier } from "../model/types";
import { finishedNotices } from "../state/finishedNotices.svelte";

/**
 * What the user should know of a chantier linked to Notion: its page is gone, a synced sprint added it, they dismissed it
 * then, or it's finished with tickets left.
 */
type ChantierNoticesProps = {
  chantier: Chantier;
  onDeleted: () => void;
};
const { chantier, onDeleted }: ChantierNoticesProps = $props();

const link = createLinkChantierMutation();
const remove = createDeleteGroupMutation("chantier", {
  onSuccess: () => onDeleted(),
});
const keep = createKeepAddedChantiersMutation();
const dismissal = createDismissAddedChantiersMutation();
const isPending = $derived(
  link.isPending || remove.isPending || keep.isPending || dismissal.isPending,
);
const error = $derived(
  link.error ?? remove.error ?? keep.error ?? dismissal.error,
);
const left = $derived(chantier.count - chantier.completedCount);
</script>

{#if chantier.notion && !chantier.notion.isAvailable}
  <aside class="notice" aria-label="Its page in Notion">
    <IconExclamationTriangle class="size-5 shrink-0 text-amber-300" />
    <p class="text">
      <span class="title">Its page isn't available in Notion anymore</span>
      <span class="detail">
        it was deleted or moved, or your token can't read it
      </span>
    </p>
    <Button
      variant="ghost"
      size="sm"
      disabled={isPending}
      onclick={() => link.mutate({ id: chantier.id, url: null })}
    >
      Remove the link
    </Button>
    <ConfirmButton
      variant="ghost"
      size="sm"
      disabled={isPending}
      onclick={() => remove.mutate(chantier.id)}
    >
      Delete the chantier
    </ConfirmButton>
  </aside>
{/if}
{#if chantier.isDismissed}
  <aside class="notice" aria-label="Whether it's listed">
    <IconRectangleStack class="size-5 shrink-0 text-pink-400" />
    <p class="text">
      <span class="title">You dismissed it</span>
      <span class="detail">it's out of your lists, but its tickets keep it</span>
    </p>
    <Button
      variant="ghost"
      size="sm"
      disabled={isPending}
      onclick={() => dismissal.mutate({ ids: [chantier.id], dismissed: false })}
    >
      Restore
    </Button>
  </aside>
{:else if chantier.fromSprint}
  <aside class="notice" aria-label="Where it comes from">
    <IconRectangleStack class="size-5 shrink-0 text-pink-400" />
    <p class="text">
      <span class="title">Added for the tickets of a sprint</span>
      <span class="detail">it goes away once it has none</span>
    </p>
    <Button
      variant="ghost"
      size="sm"
      disabled={isPending}
      onclick={() => keep.mutate([chantier.id])}
    >
      Move to my chantiers
    </Button>
  </aside>
{/if}
{#if finishedNotices.isShown(chantier)}
  <aside class="notice" aria-label="What's left of it">
    <IconFlag class="size-5 shrink-0 text-pink-400" />
    <p class="text">
      <span class="title">
        Finished in Notion with {left} incomplete
        {left === 1 ? "ticket" : "tickets"}
      </span>
      <span class="detail">
        {left === 1 ? "it stays as it is" : "they stay as they are"}
      </span>
    </p>
    <Button
      variant="ghost"
      size="sm"
      onclick={() => finishedNotices.close(chantier)}
    >
      Got it
    </Button>
  </aside>
{/if}
{#if error}
  <ErrorBanner title="Could not change the chantier" {error} />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .notice {
    @apply mt-1 flex items-center gap-2 rounded-xl bg-white/3 py-2 pr-2 pl-3.5 ring-1 ring-white/10;
  }

  .text {
    @apply ml-1 flex min-w-0 flex-1 flex-wrap items-baseline gap-x-1.5 text-sm/5;
  }

  .title {
    @apply font-medium text-white;
  }

  .detail {
    @apply text-slate-400;
  }
</style>
