<script lang="ts">
import { DropdownDivider, DropdownItem } from "#shared/ui/dropdown/index.ts";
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

const pick = (group: PlanningGroup | null) => {
  if (group?.id !== current?.id) onPick(group);
};
</script>

{#each groups.optionsFor(selected) as group (group.id)}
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
{/each}
<DropdownDivider />
<DropdownItem selected={!current} {disabled} onclick={() => pick(null)}>
  {kind === "sprint" ? "No sprint" : "No chantier"}
</DropdownItem>

<style lang="postcss">
  @reference "tailwindcss";

  .color {
    @apply mr-2 inline-block size-2.5 shrink-0 rounded-[3px];
  }

  .detail {
    @apply ml-1.5 text-white/50;
  }
</style>
