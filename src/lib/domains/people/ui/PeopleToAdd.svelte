<script lang="ts">
import Icon from "#shared/ui/atoms/Icon.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import { animateMoves } from "#shared/ui/behaviors/animateMoves.ts";
import IconGitHub from "#shared/ui/icons/IconGitHub.svelte";
import Chip from "#shared/ui/molecules/Chip.svelte";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import { type PersonToAdd, peopleToAdd } from "../model/toAdd";
import type { MissingMember, TeamPerson, TicketPerson } from "../model/types";
import { plural } from "../model/words";
import PersonAvatar from "./PersonAvatar.svelte";

/** The others who have tickets in Notion: a click adds one. */
type PeopleToAddProps = {
  everyone: readonly TicketPerson[];
  people: readonly TeamPerson[];
  missingMembers: readonly MissingMember[];
  /** The name of the sprint that the tickets of `everyone` are counted in, if there's one. */
  sprint: string | undefined;
  onAdd: (person: PersonToAdd) => void;
};
const { everyone, people, missingMembers, sprint, onAdd }: PeopleToAddProps =
  $props();

let search = $state("");
const others = $derived(peopleToAdd(everyone, people, missingMembers, ""));
const found = $derived(peopleToAdd(everyone, people, missingMembers, search));
const total = $derived(others.shown.length + others.hidden);
</script>

<Section level={3} size="caption" title="Also in your Notion tickets">
  {#if total === 0}
    <Text level="muted">Everyone who has tickets in Notion is here.</Text>
  {:else}
    {#if others.hidden > 0 || search !== ""}
      <SearchField bind:value={search} label={`Search ${total} people`} />
    {/if}
    {#if found.shown.length === 0}
      <Text level="muted">Nobody else has this name.</Text>
    {:else}
      <Inline
        as="ul"
        role="list"
        aria-label="People to add"
        class="relative"
        wrap
        {@attach animateMoves}
      >
        {#each found.shown as person (person.id)}
          <li class="max-w-full">
            <Chip
              label={person.name}
              title={person.login
                ? `Add ${person.name}, who is in your GitHub team as ${person.login}`
                : `Add ${person.name}`}
              onclick={() => onAdd(person)}
            >
              {#snippet leading()}
                <span class="-ml-1 inline-flex"><PersonAvatar {person} size="xs" /></span>
              {/snippet}
              {#snippet detail()}
                {#if person.login}
                  <Inline as="span" gap="xs">
                    <Icon icon={IconGitHub} size="xs" />{person.login}
                  </Inline>
                {:else if sprint !== undefined}
                  {plural(person.tickets, "ticket")}
                {/if}
              {/snippet}
            </Chip>
          </li>
        {/each}
      </Inline>
    {/if}
    {#if found.hidden > 0}
      <Text size="small" level="muted">
        {plural(found.hidden, "more person", "more people")}: search their name.
      </Text>
    {/if}
  {/if}
</Section>
