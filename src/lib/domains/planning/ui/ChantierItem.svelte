<script lang="ts">
import type { Day } from "#core/time";
import Dot from "#shared/ui/atoms/Dot.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import AvatarStack from "#shared/ui/molecules/AvatarStack.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import type { Selection } from "#shared/utils/selection.svelte.ts";
import { resolve } from "$app/paths";
import type { ChantierPeople } from "../model/chantierPeople";
import { isLate } from "../model/chantiers";
import {
  describeLeads,
  describeTypes,
  formatDueDay,
} from "../model/notionPages";
import type { Chantier } from "../model/types";
import type { AddedActions } from "../state/addedActions.svelte";
import AddedChantierActions from "./AddedChantierActions.svelte";
import AddedChantierPick from "./AddedChantierPick.svelte";
import ItemProgress from "./ItemProgress.svelte";
import UnavailablePage from "./UnavailablePage.svelte";

/**
 * A chantier in their list, which opens its page. One that a synced sprint added can be selected: while some are, the
 * whole row toggles its checkbox instead.
 */
type ChantierItemProps = {
  chantier: Chantier;
  today: Day;
  /** Among those that the synced sprints added. */
  selection: Selection<Chantier["id"]>;
  actions: AddedActions;
  /** Who works on it, once known. */
  people?: ChantierPeople;
};
const { chantier, today, selection, actions, people }: ChantierItemProps =
  $props();

const pickId = $props.id();
let hovered = $state(false);
const isSelecting = $derived(chantier.fromSprint && selection.ids.length > 0);
const picked = $derived(selection.has(chantier.id));

const page = $derived(chantier.notion?.page);
const late = $derived(isLate(chantier, today));
const pressed = $derived(people?.pressed);
const details = $derived(
  [
    pressed &&
      chantier.count > 0 &&
      `${pressed.count} of ${chantier.count} ${chantier.count === 1 ? "ticket" : "tickets"}`,
    page && describeTypes(page),
    page && describeLeads(page),
  ]
    .filter(Boolean)
    .join(" · "),
);
</script>

{#snippet unavailable()}
  <UnavailablePage />
{/snippet}

<ListItem
  variant="card"
  size="lg"
  bind:hovered
  href={isSelecting
    ? undefined
    : resolve("/(workspace)/chantiers/[id]", { id: chantier.id })}
  for={isSelecting ? pickId : undefined}
  selected={isSelecting && picked}
  faded={pressed?.count === 0}
  title={chantier.name}
  detail={chantier.notion && !chantier.notion.isAvailable
    ? unavailable
    : details || undefined}
>
  {#snippet leading()}
    {#if chantier.fromSprint}
      <AddedChantierPick
        id={pickId}
        {chantier}
        {picked}
        isShown={isSelecting || hovered}
        onToggle={(options) => selection.toggle(chantier.id, options)}
      />
    {:else}
      <Dot color={chantier.color} size="md" class="mx-0.5" />
    {/if}
  {/snippet}
  {#snippet trailing()}
    <Inline gap="lg">
      {#if people}
        <AvatarStack people={people.teammates} />
      {/if}
      {#if page?.dueDay}
        <Text
          as="span"
          size="small"
          level="muted"
          tone={late ? "danger" : undefined}
        >
          {late ? "Was due" : "Due"}
          {formatDueDay(page.dueDay)}
        </Text>
      {/if}
      <ItemProgress progress={chantier} color={chantier.color} lit={pressed?.lit} />
      {#if chantier.fromSprint}
        <!-- Out of reach while some are selected, but as wide: the bars don't move -->
        <div class={[isSelecting && "h-0 overflow-hidden"]} inert={isSelecting}>
          <AddedChantierActions {chantier} {actions} />
        </div>
      {/if}
    </Inline>
  {/snippet}
</ListItem>
