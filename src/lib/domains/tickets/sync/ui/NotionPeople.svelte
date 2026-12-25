<script lang="ts">
import Text from "#shared/ui/atoms/Text.svelte";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import type { Ticket } from "../../model/types";
import { peopleOf } from "../model/synced";

/** The people of a synced ticket in Notion, by name: the first one, then how many others. Nothing without any. */
type NotionPeopleProps = {
  ticket: Ticket;
};
const { ticket }: NotionPeopleProps = $props();

const people = $derived(peopleOf(ticket));
</script>

{#if people.length > 0}
  <Inline
    as="span"
    gap="xs"
    class="shrink-0"
    title={`In Notion: ${people.join(", ")}`}
  >
    <Text as="span" size="small" truncate class="max-w-32">{people[0]}</Text>
    {#if people.length > 1}
      <Text as="span" size="small" aria-hidden="true">+{people.length - 1}</Text>
      <VisuallyHidden>, {people.slice(1).join(", ")}</VisuallyHidden>
    {/if}
  </Inline>
{/if}
