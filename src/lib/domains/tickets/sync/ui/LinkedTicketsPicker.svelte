<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import {
  countLinked,
  isPicked,
  keyOf,
  pickAll,
  togglePicked,
} from "../model/linked";
import { describeChanges } from "../model/messages";
import type { LinkedTicket, PickedTicket, SyncScope } from "../model/types";

/** Picks which regular tickets become those of the pages that they link to, telling what this changes of each. */
type LinkedTicketsPickerProps = {
  linked: readonly LinkedTicket[];
  scope: SyncScope;
  /** Bindable. */
  picked: readonly PickedTicket[];
};
let {
  linked,
  scope,
  picked = $bindable(),
}: LinkedTicketsPickerProps = $props();

const uid = $props.id();
const all = $derived(pickAll(linked));
const count = $derived(countLinked(linked));
</script>

{#snippet hint()}
  <Text size="small" level="muted">
    {#if scope.kind === "sprint"}
      Those you pick become the synced ones, in their sprint and chantier in
      Notion. They keep their day, description and tags.
    {:else}
      Those you pick become the synced ones, and keep their day, sprint,
      description and tags.
    {/if}
    The others don't change: a new ticket is created besides.
    {#if linked.length > count}
      One that links to several pages is there once for each.
    {/if}
  </Text>
{/snippet}

{#snippet actions()}
  <Button
    variant="ghost"
    size="xs"
    onclick={() => (picked = picked.length > 0 ? [] : all)}
  >
    {picked.length > 0 ? "Pick none" : "Pick all"}
  </Button>
{/snippet}

<Section
  title={count === 1
    ? `One of your tickets already links to ${linked.length === 1 ? "one" : "some"} of them`
    : `${count} of your tickets already link to some of them`}
  level={3}
  size="control"
  {hint}
  actions={all.length > 1 ? actions : undefined}
  class="min-h-0"
>
  <Card padding="none" class="flex min-h-0 flex-col">
    <ScrollArea contained padding="xs">
      <List items={linked} itemKey={keyOf}>
        {#snippet item(ticket)}
          {@const changes = describeChanges(ticket, scope)}
          {@const id = `${uid}-${keyOf(ticket)}`}
          {#snippet leading()}
            <Checkbox
              {id}
              checked={isPicked(picked, ticket)}
              onchange={() => (picked = togglePicked(picked, ticket))}
            />
          {/snippet}
          {#snippet detail()}
            <Text as="span" size="small" tone="warning">
              {changes.join(" · ")}
            </Text>
          {/snippet}
          <ListItem
            size="sm"
            for={id}
            title={ticket.title}
            struck={ticket.completed}
            {leading}
            detail={changes.length > 0 ? detail : undefined}
            truncate={false}
          />
        {/snippet}
      </List>
    </ScrollArea>
  </Card>
</Section>
