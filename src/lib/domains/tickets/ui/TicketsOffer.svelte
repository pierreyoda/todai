<script lang="ts">
import type { ClassValue } from "svelte/elements";
import { SvelteSet } from "svelte/reactivity";
import Button from "#shared/ui/atoms/Button.svelte";
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import Banner from "#shared/ui/organisms/Banner.svelte";
import List from "#shared/ui/organisms/List.svelte";
import type { IconComponent } from "#shared/ui/props.ts";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import type { Ticket } from "../model/types";

/** Offers to do something of `tickets`, at once or only of those that the user picks. */
type TicketsOfferProps = {
  tickets: readonly Ticket[];
  /** For screen readers. */
  label: string;
  icon: IconComponent;
  title: string;
  detail: string;
  /** What's done of them, e.g. "Add". */
  verb: string;
  /** What's done of all of them, e.g. "Add all". */
  verbAll: string;
  /** Where they aren't offered again once left out, e.g. "this chantier". */
  leftFor: string;
  /** Where a ticket is now, if it's worth telling. */
  placeOf?: (ticket: Ticket) => string;
  /** Whether they can all be left out at once. */
  canLeave?: boolean;
  isPending: boolean;
  /** Told as it is. */
  error?: string;
  /** Resolves once done, or fails. */
  onPicked: (
    picked: readonly Ticket[],
    left: readonly Ticket[],
  ) => Promise<unknown>;
  class?: ClassValue;
};
const {
  tickets,
  label,
  icon,
  title,
  detail,
  verb,
  verbAll,
  leftFor,
  placeOf,
  canLeave = false,
  isPending,
  error,
  onPicked,
  class: extraClass,
}: TicketsOfferProps = $props();

const uid = $props.id();
let choosing = $state(false);
/** The IDs of those left out. */
const left = new SvelteSet<string>();
const picked = $derived(tickets.filter(({ id }) => !left.has(id)));

const submit = (chosen: readonly Ticket[]) =>
  onPicked(
    chosen,
    tickets.filter((ticket) => !chosen.includes(ticket)),
  ).then(
    () => (choosing = false),
    // Told by `error`
    () => {},
  );
</script>

<Banner {label} {icon} {title} {detail} {error} open={choosing} class={extraClass}>
  {#snippet actions()}
    {#if choosing}
      <Button
        variant="ghost"
        size="sm"
        disabled={isPending}
        onclick={() => (choosing = false)}
      >
        Cancel
      </Button>
      <Button
        variant="secondary"
        size="sm"
        disabled={isPending}
        onclick={() => submit(picked)}
      >
        {verb} {picked.length > 0 ? picked.length : "none"}
      </Button>
    {:else}
      {#if canLeave}
        <Button
          variant="ghost"
          size="sm"
          disabled={isPending}
          onclick={() => submit([])}
        >
          Leave {tickets.length === 1 ? "it" : "them"}
        </Button>
      {/if}
      <Button
        variant="ghost"
        size="sm"
        disabled={isPending}
        onclick={() => {
          left.clear();
          choosing = true;
        }}
      >
        Choose
      </Button>
      <Button
        variant="secondary"
        size="sm"
        disabled={isPending}
        onclick={() => submit(tickets)}
      >
        {tickets.length === 1 ? `${verb} it` : verbAll}
      </Button>
    {/if}
  {/snippet}
  <Stack gap="xs">
    <!-- Scrolls on its own, so that the rest of the page stays in view -->
    <ScrollArea class="max-h-56">
      <List items={tickets}>
        {#snippet item(ticket)}
          <ListItem
            size="sm"
            for={`${uid}-${ticket.id}`}
            title={ticket.title}
            struck={ticket.completed}
            trailing={placeOf?.(ticket)}
          >
            {#snippet leading()}
              <Checkbox
                id={`${uid}-${ticket.id}`}
                checked={!left.has(ticket.id)}
                onchange={() => {
                  if (!left.delete(ticket.id)) left.add(ticket.id);
                }}
              />
            {/snippet}
          </ListItem>
        {/snippet}
      </List>
    </ScrollArea>
    {#if left.size > 0}
      <Text size="small" level="muted" class="mx-2">
        {left.size === 1 ? "The other one isn't" : "The others aren't"}
        offered for {leftFor} again.
      </Text>
    {/if}
  </Stack>
</Banner>
