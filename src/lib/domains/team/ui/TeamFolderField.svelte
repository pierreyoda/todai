<script lang="ts">
import Code from "#shared/ui/atoms/Code.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldRadio from "#shared/ui/molecules/FieldRadio.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import type { TeamRepository } from "../model/types";

/** The team folder in a repository: a new one, or one of those found there, else its path. */
type TeamFolderFieldProps = {
  repository: TeamRepository;
  creating: boolean;
  /** Bindable: as typed, for an existing one too. */
  folder: string;
};
let {
  repository,
  creating,
  folder = $bindable(),
}: TeamFolderFieldProps = $props();

/** Whether to type its path rather than picking one. */
const typed = $derived(
  creating || repository.teams.length === 0 || repository.hasMore,
);
</script>

{#if !creating}
  {#if repository.teams.length > 0}
    <FieldRadio
      label="Team"
      variant="card"
      options={repository.teams.map((team) => ({
        value: team.folder,
        label: team.name,
      }))}
      bind:value={folder}
    >
      {#snippet trailing({ value })}
        {#if value}
          <Code>{value}</Code>
        {:else}
          <Text as="span" size="small" level="muted">Root of the repository</Text>
        {/if}
      {/snippet}
    </FieldRadio>
  {:else if !repository.hasMore}
    <Text level="muted" role="status">
      No team found on this branch. If someone just created it, their pull
      request must be merged first.
    </Text>
  {/if}
{/if}
{#if typed}
  <FieldText
    bind:value={folder}
    label="Folder"
    placeholder="Root of the repository"
    autocomplete="off"
    spellcheck={false}
    hint={repository.hasMore && !creating
      ? "This repository has too many files to find all its teams: type the path of its folder if it's not listed."
      : undefined}
  />
{/if}
