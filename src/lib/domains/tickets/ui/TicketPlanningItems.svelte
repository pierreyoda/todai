<script lang="ts">
import { FROM_SPRINTS } from "#domains/planning";
import DropdownDivider from "#shared/ui/molecules/DropdownDivider.svelte";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import DropdownSection from "#shared/ui/molecules/DropdownSection.svelte";
import type { PlanningGroupKind } from "../model/types";
import type {
  createPlanningGroups,
  PlanningGroup,
} from "../state/planningGroups.svelte";

/** In a menu: which sprint, or which chantier, a ticket is planned in, or none. */
type TicketPlanningItemsProps = {
  kind: PlanningGroupKind;
  groups: ReturnType<typeof createPlanningGroups>;
  selected: PlanningGroup["id"] | null;
  disabled?: boolean;
  /** Called with another one only. */
  onPick: (group: PlanningGroup | null) => void;
};
const { kind, groups, selected, disabled, onPick }: TicketPlanningItemsProps =
  $props();

/** Not a deleted one, which counts as none. */
const current = $derived(groups.find(selected));

const options = $derived(groups.optionsFor(selected));
const own = $derived(options.filter(({ isAdded }) => !isAdded));
/** After "none", as there can be many of them. */
const added = $derived(options.filter(({ isAdded }) => isAdded));

const pick = (group: PlanningGroup | null) => {
  if (group?.id !== current?.id) onPick(group);
};
</script>

{#snippet item(group: PlanningGroup)}
  <DropdownItem
    selected={current?.id === group.id}
    {disabled}
    onclick={() => pick(group)}
  >
    {#if group.color}
      <span class="color" style:background-color={group.color}></span>
    {/if}
    {group.name}
    {#if group.detail}
      <span class="detail">{group.detail}</span>
    {/if}
  </DropdownItem>
{/snippet}

{#each own as group (group.id)}
  {@render item(group)}
{/each}
{#if own.length > 0}
  <DropdownDivider />
{/if}
<DropdownItem selected={!current} {disabled} onclick={() => pick(null)}>
  {kind === "sprint" ? "No sprint" : "No chantier"}
</DropdownItem>
{#if added.length > 0}
  <DropdownDivider />
  <DropdownSection heading={FROM_SPRINTS}>
    {#each added as group (group.id)}
      {@render item(group)}
    {/each}
  </DropdownSection>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .color {
    @apply mr-2 inline-block size-2.5 shrink-0 rounded-[3px];
  }

  .detail {
    @apply ml-1.5 text-white/50;
  }
</style>
