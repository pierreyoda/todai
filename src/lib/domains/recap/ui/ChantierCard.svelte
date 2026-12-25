<script lang="ts">
import { dateToTodaiDate } from "#core/time";
import { isLate, progressBar } from "#domains/planning";
import { MemberAvatar } from "#domains/team";
import Dot from "#shared/ui/atoms/Dot.svelte";
import Heading from "#shared/ui/atoms/Heading.svelte";
import Pressable from "#shared/ui/atoms/Pressable.svelte";
import ProgressBar from "#shared/ui/atoms/ProgressBar.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { spotOf } from "../model/recap";
import type { ChantierGroup, RecapPerson, RecapTicket } from "../model/types";
import { formatDue, leftWords } from "../model/words";
import type { ChantierFocus } from "../state/chantierFocus.svelte";
import CardTickets from "./CardTickets.svelte";

/** What someone does in a chantier, or without any. */
type ChantierCardProps = {
  group: ChantierGroup;
  /** Who else has tickets of the chantier in the sprint. */
  others: readonly RecapPerson[];
  focus: ChantierFocus;
  onOpen: (id: RecapTicket["id"]) => void;
};
const { group, others, focus, onOpen }: ChantierCardProps = $props();

/** As many as there's room for. */
const MAX_OTHERS = 6;

const { chantier, tickets, counts, progress } = $derived(group);
const isPinned = $derived(!!chantier && focus.pinned === chantier.id);
let pointed = $state<RecapTicket["id"] | null>(null);
const spot = $derived(spotOf(tickets, pointed));
const today = $derived(dateToTodaiDate(new Date()));
const dueDay = $derived(
  chantier && isLate(chantier, today) ? chantier.notion?.page?.dueDay : null,
);
const shownOthers = $derived(
  others.length > MAX_OTHERS ? others.slice(0, MAX_OTHERS - 1) : others,
);
</script>

<!-- The pointer only shows more of what its button does -->
<Card
  as="article"
  padding="md"
  gap="sm"
  variant={chantier ? "solid" : "dashed"}
  interactive={!!chantier}
  selected={isPinned}
  color={chantier?.color}
  faded={focus.isFaded(chantier?.id ?? null)}
  onpointerenter={() => chantier && focus.hover(chantier.id)}
  onpointerleave={() => focus.hover(null)}
>
  <Heading level={3}>
    {#if chantier}
      {@const { id, name, color } = chantier}
      <Pressable
        shape="bare"
        data-card-action
        class="flex w-full items-center gap-2"
        title={name}
        aria-pressed={isPinned}
        onclick={() => focus.toggle(id)}
      >
        <Dot {color} />
        <Text as="span" size="control" level="strong" weight="semibold" truncate>
          {name}
        </Text>
      </Pressable>
    {:else}
      No chantier
    {/if}
  </Heading>
  <ProgressBar
    {...progressBar(progress)}
    tone="neutral"
    color={chantier?.color}
    spot={spot && { ...spot, key: spot.state }}
  />
  <Text size="small" level="muted" tabular>
    {#each leftWords(counts) as words, index (words)}
      {index > 0 ? " · " : ""}<Text
        as="span"
        size="small"
        level={index === 0 ? "strong" : "muted"}>{words}</Text>
    {:else}
      <Text as="span" size="small" level="strong">Done</Text>
    {/each}
    {#if dueDay}
      {" · "}<Text as="span" size="small" tone="danger" class="inline-block"
        >Was due {formatDue(dueDay, today)}</Text
      >
    {/if}
  </Text>
  <CardTickets {tickets} {onOpen} onPoint={(id) => (pointed = id)} />
  {#if others.length > 0}
    <!-- Above what picks the card, for the tooltips -->
    <Inline gap="xs" class="relative">
      <Text as="span" size="small" level="muted" class="flex-1">Also on it</Text>
      {#each shownOthers as person (person.id)}
        <MemberAvatar name={person.name} label={person.name} />
      {/each}
      {#if shownOthers.length < others.length}
        <Text
          as="span"
          size="small"
          level="muted"
          title={others.slice(shownOthers.length).map(({ name }) => name).join(", ")}
          >+{others.length - shownOthers.length}</Text
        >
      {/if}
    </Inline>
  {/if}
</Card>
