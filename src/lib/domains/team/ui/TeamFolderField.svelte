<script lang="ts">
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

const groupName = $props.id();
/** Whether to type its path rather than picking one. */
const typed = $derived(
  creating || repository.teams.length === 0 || repository.hasMore,
);
</script>

{#if !creating}
  {#if repository.teams.length > 0}
    <fieldset class="teams">
      <legend class="label">Team</legend>
      {#each repository.teams as team (team.folder)}
        <label class={["team", folder === team.folder && "picked"]}>
          <input
            type="radio"
            name={groupName}
            value={team.folder}
            bind:group={folder}
          />
          <span class="name">{team.name}</span>
          <span class="folder">{team.folder || "Root of the repository"}</span>
        </label>
      {/each}
    </fieldset>
  {:else if !repository.hasMore}
    <p class="hint" role="status">
      No team found on this branch. If someone just created it, their pull
      request must be merged first.
    </p>
  {/if}
{/if}
{#if typed}
  <div class="typed">
    <FieldText
      bind:value={folder}
      label="Folder"
      placeholder="Root of the repository"
      autocomplete="off"
      spellcheck={false}
    />
    {#if repository.hasMore && !creating}
      <p class="hint">
        This repository has too many files to find all its teams: type the path
        of its folder if it's not listed.
      </p>
    {/if}
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .teams {
    @apply m-0 flex flex-col gap-2 border-0 p-0;
  }

  /* As the fields' labels */
  .label {
    @apply mb-1.5 p-0 text-sm/5 font-medium text-slate-300;
  }

  .team {
    @apply flex cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 ring-1 ring-white/10 transition-colors hover:bg-white/5;

    &.picked {
      @apply bg-white/6 ring-pink-400/60;
    }

    input {
      @apply size-4 accent-pink-500;
    }
  }

  .name {
    @apply min-w-0 flex-1 truncate text-sm/5 font-medium text-white;
  }

  .folder {
    @apply min-w-0 truncate font-mono text-xs/5 text-slate-400;
  }

  .typed {
    @apply flex flex-col gap-1.5;
  }

  .hint {
    @apply text-[13px]/5 text-slate-400;
  }
</style>
