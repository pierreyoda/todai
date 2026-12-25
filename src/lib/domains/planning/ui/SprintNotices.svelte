<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import Banner from "#shared/ui/organisms/Banner.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import {
  createDeleteGroupMutation,
  createKeepSprintMutation,
} from "../api/mutations";
import type { Sprint } from "../model/types";

/** Asks what becomes of a sprint whose page is gone from Notion. */
type SprintNoticesProps = { sprint: Sprint; onDeleted: () => void };
const { sprint, onDeleted }: SprintNoticesProps = $props();

const keep = createKeepSprintMutation();
const remove = createDeleteGroupMutation("sprint", {
  onSuccess: () => onDeleted(),
});
const isPending = $derived(keep.isPending || remove.isPending);
const error = $derived(keep.error ?? remove.error);
</script>

{#if sprint.notion && !sprint.notion.isAvailable}
  <Banner
    tone="warning"
    icon={IconExclamationTriangle}
    size="sm"
    label="Its page in Notion"
    title="Its page isn't available in Notion anymore"
    detail="deleting the sprint keeps its tickets"
    class="mt-1"
  >
    {#snippet actions()}
      <Button
        variant="ghost"
        size="sm"
        disabled={isPending}
        onclick={() => keep.mutate(sprint.id)}
      >
        Keep it as your own
      </Button>
      <ConfirmButton
        variant="ghost"
        size="sm"
        disabled={isPending}
        onclick={() => remove.mutate(sprint.id)}
      >
        Delete the sprint
      </ConfirmButton>
    {/snippet}
  </Banner>
{/if}
{#if error}
  <ErrorBanner title="Could not change the sprint" {error} />
{/if}
