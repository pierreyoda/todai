<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import IconRectangleStack from "#shared/ui/icons/IconRectangleStack.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import Banner from "#shared/ui/organisms/Banner.svelte";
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
  <Banner
    tone="warning"
    icon={IconExclamationTriangle}
    size="sm"
    label="Its page in Notion"
    title="Its page isn't available in Notion anymore"
    detail="it was deleted or moved, or your token can't read it"
    class="mt-1"
  >
    {#snippet actions()}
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
    {/snippet}
  </Banner>
{/if}
{#if chantier.isDismissed}
  <Banner
    icon={IconRectangleStack}
    size="sm"
    label="Whether it's listed"
    title="You dismissed it"
    detail="it's out of your lists, but its tickets keep it"
    class="mt-1"
  >
    {#snippet actions()}
      <Button
        variant="ghost"
        size="sm"
        disabled={isPending}
        onclick={() =>
          dismissal.mutate({ ids: [chantier.id], dismissed: false })}
      >
        Restore
      </Button>
    {/snippet}
  </Banner>
{:else if chantier.fromSprint}
  <Banner
    icon={IconRectangleStack}
    size="sm"
    label="Where it comes from"
    title="Added for the tickets of a sprint"
    detail="it goes away once it has none"
    class="mt-1"
  >
    {#snippet actions()}
      <Button
        variant="ghost"
        size="sm"
        disabled={isPending}
        onclick={() => keep.mutate([chantier.id])}
      >
        Move to my chantiers
      </Button>
    {/snippet}
  </Banner>
{/if}
{#if finishedNotices.isShown(chantier)}
  <Banner
    icon={IconFlag}
    size="sm"
    label="What's left of it"
    title={`Finished in Notion with ${left} incomplete ${left === 1 ? "ticket" : "tickets"}`}
    detail={left === 1 ? "it stays as it is" : "they stay as they are"}
    class="mt-1"
  >
    {#snippet actions()}
      <Button
        variant="ghost"
        size="sm"
        onclick={() => finishedNotices.close(chantier)}
      >
        Got it
      </Button>
    {/snippet}
  </Banner>
{/if}
{#if error}
  <ErrorBanner title="Could not change the chantier" {error} />
{/if}
