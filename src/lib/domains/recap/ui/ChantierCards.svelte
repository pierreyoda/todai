<script lang="ts">
import type { UUID } from "node:crypto";
import type { TeamPerson } from "#domains/people";
import Dot from "#shared/ui/atoms/Dot.svelte";
import Pressable from "#shared/ui/atoms/Pressable.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import type { ChantierCards } from "../model/chantiers";
import type { ChantierGroup, RecapTicket } from "../model/types";
import { describeLeft, plural } from "../model/words";
import type { ChantierFocus } from "../state/chantierFocus.svelte";
import ChantierCard from "./ChantierCard.svelte";
import ShowMore from "./ShowMore.svelte";

/** What someone does, chantier by chantier: the dismissed and finished ones take less room. */
type ChantierCardsProps = {
  groups: ChantierCards;
  /** Whose cards they are: `null` for nobody's. */
  person: TeamPerson | null;
  /** Who has tickets of each chantier. */
  peopleOf: ReadonlyMap<UUID, readonly TeamPerson[]>;
  focus: ChantierFocus;
  onOpen: (id: RecapTicket["id"]) => void;
};
const { groups, person, peopleOf, focus, onOpen }: ChantierCardsProps =
  $props();

const FIRST_DISMISSED = 5;

const { cards, dismissed, finished } = $derived(groups);
let showsDismissed = $state(false);
const shownDismissed = $derived(
  showsDismissed ? dismissed : dismissed.slice(0, FIRST_DISMISSED),
);
const othersOf = ({ chantier }: ChantierGroup) =>
  (chantier && peopleOf.get(chantier.id)?.filter((it) => it !== person)) || [];
</script>

{#each cards as group (group.chantier?.id)}
  <ChantierCard {group} others={othersOf(group)} {focus} {onOpen} />
{/each}
{#if dismissed.length > 0}
  <Section title="Dismissed chantiers" level={3} size="caption" class="mt-1">
    <List gap="xs">
      {#each shownDismissed as { chantier, counts } (chantier?.id)}
        {#if chantier}
          {@const { id, name, color } = chantier}
          <Card
            as="li"
            padding="xs"
            interactive
            selected={focus.pinned === id}
            {color}
            faded={focus.isFaded(id)}
            onpointerenter={() => focus.hover(id)}
            onpointerleave={() => focus.hover(null)}
          >
            <Pressable
              shape="bare"
              data-card-action
              class="mx-2 flex items-center gap-2"
              title={name}
              aria-pressed={focus.pinned === id}
              onclick={() => focus.toggle(id)}
            >
              <Dot {color} />
              <Text as="span" level="muted" truncate class="flex-1">{name}</Text>
              <Text as="span" size="small" level="muted" tabular class="shrink-0">
                {describeLeft(counts)}
              </Text>
            </Pressable>
          </Card>
        {/if}
      {/each}
    </List>
    {#if dismissed.length > FIRST_DISMISSED}
      <ShowMore bind:open={showsDismissed} class="self-start">
        {showsDismissed
          ? "Show less"
          : `${dismissed.length - FIRST_DISMISSED} more`}
      </ShowMore>
    {/if}
  </Section>
{/if}
{#if finished.length > 0}
  <Collapse size="small" heading={plural(finished.length, "finished chantier")}>
    <!-- The margins are for the outlines, which would be cut -->
    <Stack class="m-1">
      {#each finished as group (group.chantier?.id)}
        <ChantierCard {group} others={othersOf(group)} {focus} {onOpen} />
      {/each}
    </Stack>
  </Collapse>
{/if}
