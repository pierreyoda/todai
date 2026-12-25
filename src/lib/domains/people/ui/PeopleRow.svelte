<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import PersonToggle from "#shared/ui/molecules/PersonToggle.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import { avatarOf } from "../model/avatar";
import { alsoCancelled, plural } from "../model/words";
import type { PeopleFilter } from "../state/peopleFilter.svelte";

/** Whose tickets to show, with how far they are: nothing if there's nothing to choose. */
type PeopleRowProps = {
  filter: PeopleFilter;
  /** For its placement only. */
  class?: string;
};
const { filter, class: extraClass }: PeopleRowProps = $props();

/** In place of the initials. */
const SIGNS: Record<string, string> = { others: "…", unknown: "?" };
</script>

{#if filter.groups.length > 0}
  <ScrollArea axis="horizontal" fade class={["shrink-0", extraClass]}>
    <Inline role="group" aria-label="Whose tickets are shown" gap="xs">
      {#each filter.groups as { key, person, name, count, completedCount, cancelledCount, percent } (key)}
        {@const pressed = filter.isPressed(key)}
        <PersonToggle
          {...person ? avatarOf(person) : { name: null, sign: SIGNS[key] }}
          label={name}
          detail={`${completedCount} / ${count}`}
          value={percent}
          title={`${person?.name ?? name}: ${completedCount} of ${plural(count, "ticket")} completed${alsoCancelled(cancelledCount)}`}
          {pressed}
          faded={filter.isActive && !pressed}
          onclick={() => filter.toggle(key)}
        />
      {/each}
      {#if filter.isTeamEmpty}
        <Button
          variant="ghost"
          size="sm"
          icon={IconUsers}
          class="shrink-0"
          onclick={() => goto(`${resolve("/settings/team")}#people`)}
        >
          Choose people
        </Button>
      {/if}
    </Inline>
  </ScrollArea>
{/if}
