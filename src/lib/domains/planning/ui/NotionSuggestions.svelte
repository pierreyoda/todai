<script lang="ts">
import { slide } from "svelte/transition";
import Button from "#shared/ui/atoms/Button.svelte";
import IconArrowDownTray from "#shared/ui/icons/IconArrowDownTray.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import { createDismissSuggestionsMutation } from "../api/mutations";
import { nameSome } from "../model/notionPages";
import type { ChantierPage } from "../model/notionTypes";

/** Tells about the new chantiers of the Notion database that match the user's filters, if any. */
type NotionSuggestionsProps = {
  pages: readonly ChantierPage[];
  onReview: () => void;
};
const { pages, onReview }: NotionSuggestionsProps = $props();

const dismiss = createDismissSuggestionsMutation();
</script>

{#if pages.length > 0}
  <aside
    class="suggestions"
    aria-label="New chantiers in Notion"
    transition:slide={{ duration: 200 }}
  >
    <div class="line">
      <span class="icon"><IconArrowDownTray /></span>
      <p class="text">
        <span class="title">
          {pages.length} new {pages.length === 1 ? "chantier" : "chantiers"} in Notion
        </span>
        <span class="detail">{nameSome(pages)}</span>
      </p>
      <Button
        variant="ghost"
        size="sm"
        disabled={dismiss.isPending}
        onclick={() => dismiss.mutate(pages.map(({ pageId }) => pageId))}
      >
        Dismiss
      </Button>
      <Button variant="secondary" size="sm" onclick={onReview}>Review</Button>
    </div>
    {#if dismiss.error}
      <ErrorBanner title="Could not dismiss them" error={dismiss.error} />
    {/if}
  </aside>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  /* As the offer at the end of a sprint */
  .suggestions {
    @apply flex shrink-0 flex-col rounded-xl bg-white/3 ring-1 ring-white/10;
  }

  .line {
    @apply flex items-center gap-2 px-3.5 py-2.5;
  }

  .icon {
    @apply mr-1 grid size-8 shrink-0 place-items-center rounded-full bg-pink-400/12 text-pink-400;

    > :global(svg) {
      @apply size-4;
    }
  }

  .text {
    @apply flex min-w-0 flex-1 flex-wrap items-baseline gap-x-1.5 text-sm/5;
  }

  .title {
    @apply font-medium text-white;
  }

  .detail {
    @apply text-slate-400;
  }
</style>
