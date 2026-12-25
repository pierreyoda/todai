<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { dateToTodaiDate } from "#core/time";
import { VerticalCalendar } from "#domains/agenda";
import type { Tag } from "#domains/tags";
import { tagsQueryOptions } from "#domains/tags";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Page from "#shared/ui/wrappers/Page.svelte";
import { sidePanelTags } from "#shell/sidePanelTags.svelte.ts";

const day = dateToTodaiDate(new Date());
const tags = createQuery(() => tagsQueryOptions);
let selectedTagId = $state<Tag["id"] | null>(null);
sidePanelTags.show(() => ({
  list: tags.isLoading ? "loading" : tags.error ? "error" : (tags.data ?? []),
  selectedId: selectedTagId,
  onSelect: (id) => (selectedTagId = id),
}));
</script>

{#if tags.isLoading}
  <LoadingState label="Loading the tags…" />
{:else if tags.error}
  <ErrorState title="Could not load the tags" />
{:else}
  <Page>
    <VerticalCalendar tags={tags.data ?? []} {selectedTagId} today={day} />
  </Page>
{/if}
