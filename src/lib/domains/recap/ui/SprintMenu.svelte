<script lang="ts">
import type { UUID } from "node:crypto";
import { dateToTodaiDate, formatWeek } from "#core/time";
import { isUnused, type Sprint, sprintsByState } from "#domains/planning";
import Icon from "#shared/ui/atoms/Icon.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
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
      <Icon icon={IconFlag} tone="neutral" />
    {/snippet}
    <Text as="span" size="control" level="strong" weight="medium">{sprint.name}</Text>
    <Text as="span" level="muted" class="ml-1">{daysOf(sprint)}</Text>
  </DropdownSelect>
  <DropdownMenu
    placement="bottom-end"
    keepOpenOnClick={false}
    compact
  >
    {#each sections as { heading, items } (heading)}
      <DropdownSection label={heading}>
        {#each items as item (item.id)}
          <DropdownItem
            selected={item.id === sprint.id}
            detail={daysOf(item)}
            onclick={() => onPick(item.id)}
          >
            {item.name}
          </DropdownItem>
        {/each}
      </DropdownSection>
    {/each}
  </DropdownMenu>
</Dropdown>
