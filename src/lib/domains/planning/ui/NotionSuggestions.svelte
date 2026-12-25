<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import IconArrowDownTray from "#shared/ui/icons/IconArrowDownTray.svelte";
import Banner from "#shared/ui/organisms/Banner.svelte";
import { errorMessage } from "#shared/utils/errors.ts";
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
  <Banner
    icon={IconArrowDownTray}
    label="New chantiers in Notion"
    title={`${pages.length} new ${pages.length === 1 ? "chantier" : "chantiers"} in Notion`}
    detail={nameSome(pages)}
    error={dismiss.error
      ? ["Could not dismiss them", errorMessage(dismiss.error)]
          .filter(Boolean)
          .join(": ")
      : undefined}
  >
    {#snippet actions()}
      <Button
        variant="ghost"
        size="sm"
        disabled={dismiss.isPending}
        onclick={() => dismiss.mutate(pages.map(({ pageId }) => pageId))}
      >
        Dismiss
      </Button>
      <Button variant="secondary" size="sm" onclick={onReview}>Review</Button>
    {/snippet}
  </Banner>
{/if}
