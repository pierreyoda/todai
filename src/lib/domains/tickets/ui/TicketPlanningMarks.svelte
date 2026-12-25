<script lang="ts">
import { dateToTodaiDate, formatRelativeDay } from "#core/time";
import Icon from "#shared/ui/atoms/Icon.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import TagLabel from "#shared/ui/molecules/TagLabel.svelte";
import type { IconComponent } from "#shared/ui/props.ts";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import type { createTicketPlanning } from "../state/planningGroups.svelte";
import { SPRINT_FROM_NOTION } from "../sync/model/synced";

/** What a ticket is planned on besides its view: its chantier, its sprint and its day. */
type TicketPlanningMarksProps = {
  planning: ReturnType<typeof createTicketPlanning>["current"];
};
const { planning }: TicketPlanningMarksProps = $props();

const day = $derived.by(() => {
  if (!planning.day) return null;
  const words = formatRelativeDay(planning.day, dateToTodaiDate(new Date()));
  return words.charAt(0).toUpperCase() + words.slice(1);
});
</script>

{#snippet mark(icon: IconComponent, name: string, title: string)}
  <Inline as="span" gap="xs" class="shrink-0" {title}>
    <Icon {icon} tone="neutral" />
    <Text as="span" size="small" truncate class="max-w-48">{name}</Text>
  </Inline>
{/snippet}

{#if planning.chantier}
  {@const { name, color = "" } = planning.chantier}
  <TagLabel {name} {color} title={`Chantier: ${name}`} class="max-w-52" />
{/if}
{#if planning.sprint}
  {@const { name } = planning.sprint}
  {@render mark(
    IconFlag,
    name,
    planning.isSprintLocked
      ? `Sprint: ${name}. ${SPRINT_FROM_NOTION}`
      : `Sprint: ${name}`,
  )}
{/if}
{#if day}
  {@render mark(IconCalendar, day, `Day: ${day}`)}
{/if}
