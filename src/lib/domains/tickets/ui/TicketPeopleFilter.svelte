<script lang="ts">
import SegmentedControl from "#shared/ui/molecules/SegmentedControl.svelte";
import type { TicketPeople } from "../state/ticketPeople.svelte";

/** Chooses whose tickets of a sprint are shown: nothing if they're all the user's. */
type TicketPeopleFilterProps = {
  people: TicketPeople;
};
const { people }: TicketPeopleFilterProps = $props();

const OPTIONS = [
  { value: "everyone", label: "Everyone" },
  {
    value: "mine",
    label: "Mine",
    title: "Those you have in Notion, and those that aren't from Notion",
  },
] as const;
</script>

{#if people.isAvailable}
  <SegmentedControl
    label="Whose tickets are shown"
    options={OPTIONS}
    value={people.current}
    onPick={people.pick}
  />
{/if}
