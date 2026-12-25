<script lang="ts">
import type { Snippet } from "svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import type { Ticket } from "../../model/types";
import { describePeople, uniqueIdOf } from "../model/changes";

/** A ticket of the review: its ID and its title, then what becomes of it. */
type ReviewRowProps = {
  ticket: Ticket;
  /** The user's name in Notion: the other people of the ticket are told. */
  me?: string;
  /** Under the title. */
  note?: string | null;
  /** At its end. */
  children?: Snippet;
};
const { ticket, me, note, children }: ReviewRowProps = $props();

const people = $derived(describePeople(ticket, me));
const uniqueId = $derived(uniqueIdOf(ticket));
</script>

{#snippet id()}
  <Text
    as="span"
    size="small"
    level="muted"
    tabular
    truncate
    title={uniqueId}
    class="w-17"
  >
    {uniqueId}
  </Text>
{/snippet}

{#snippet noted()}
  <Text as="span" size="small" tone="warning">{note}</Text>
{/snippet}

{#snippet end()}
  <Inline gap="xs" justify="end" class="max-w-60">{@render children?.()}</Inline>
{/snippet}

<ListItem
  leading={uniqueId ? id : undefined}
  title={ticket.title}
  detail={note ? noted : (people ?? undefined)}
  trailing={children ? end : undefined}
/>
