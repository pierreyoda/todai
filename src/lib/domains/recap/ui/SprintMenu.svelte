<script lang="ts">
import type { UUID } from "node:crypto";
import { dateToTodaiDate, formatWeek } from "#core/time";
import { isUnused, type Sprint, sprintsByState } from "#domains/planning";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import DropdownSection from "#shared/ui/molecules/DropdownSection.svelte";
import DropdownSelect from "#shared/ui/molecules/DropdownSelect.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";

/** Picks the sprint to show, by state as on the page of the sprints. */
type SprintMenuProps = {
  sprints: readonly Sprint[];
  sprint: Sprint;
  onPick: (id: UUID) => void;
};
const { sprints, sprint, onPick }: SprintMenuProps = $props();

const byState = $derived(sprintsByState(sprints, dateToTodaiDate(new Date())));
const sections = $derived(
  [
    { heading: "Current", items: byState.current },
    { heading: "Upcoming", items: byState.upcoming },
    { heading: "Ended", items: byState.ended.filter((it) => !isUnused(it)) },
  ].filter(({ items }) => items.length > 0),
);
const daysOf = ({ startDay, endDay }: Sprint) =>
  formatWeek({ start: startDay, end: endDay });
</script>

<Dropdown>
  <DropdownSelect title="Which sprint to show">
    {#snippet leading()}
      <IconFlag class="shrink-0 text-slate-400" />
    {/snippet}
    <span class="font-medium">{sprint.name}</span>
    <span class="ml-1 text-[13px] text-slate-400">{daysOf(sprint)}</span>
  </DropdownSelect>
  <DropdownMenu
    placement="bottom-end"
    keepOpenOnClick={false}
    class="max-h-96!"
  >
    {#each sections as { heading, items } (heading)}
      <DropdownSection {heading}>
        {#each items as item (item.id)}
          <DropdownItem
            selected={item.id === sprint.id}
            onclick={() => onPick(item.id)}
          >
            <span class="item">
              <span class="truncate">{item.name}</span>
              <span class="days">{daysOf(item)}</span>
            </span>
          </DropdownItem>
        {/each}
      </DropdownSection>
    {/each}
  </DropdownMenu>
</Dropdown>

<style lang="postcss">
  @reference "tailwindcss";

  .item {
    @apply flex max-w-80 items-baseline justify-between gap-6;
  }

  .days {
    @apply shrink-0 text-xs tabular-nums opacity-60;
  }
</style>
