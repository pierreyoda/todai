<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { NotePanel, noteQueryOptions } from "#domains/notes";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import type { PageProps } from "./$types";

const { data }: PageProps = $props();
const day = $derived(data.day);

const note = createQuery(() => noteQueryOptions(day));
</script>

<!-- Kept once loaded, even if refetching it fails: the editor holds what's being written. Started over for
     another day's note, whose page is the same. -->
{#if note.data !== undefined}
  {#key day}
    <NotePanel {day} note={note.data} />
  {/key}
{:else if note.isError}
  <ErrorState title="Could not load this note" />
{:else}
  <LoadingState label="Loading the note…" />
{/if}
