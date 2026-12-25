<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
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
  <aside class="notice" aria-label="Its page in Notion">
    <IconExclamationTriangle class="size-5 shrink-0 text-amber-300" />
    <p class="text">
      <span class="title">Its page isn't available in Notion anymore</span>
      <span class="detail">deleting the sprint keeps its tickets</span>
    </p>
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
  </aside>
{/if}
{#if error}
  <ErrorBanner title="Could not change the sprint" {error} />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  /* As `ChantierNotices` */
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
