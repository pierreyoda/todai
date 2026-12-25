<script lang="ts">
import { MarkdownContent, taskProgress, toggleTask } from "#core/markdown";
import Button from "#shared/ui/atoms/Button.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconArrowRight from "#shared/ui/icons/IconArrowRight.svelte";
import IconBars3BottomLeft from "#shared/ui/icons/IconBars3BottomLeft.svelte";
import HoverCard from "#shared/ui/organisms/HoverCard.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { createSetTicketDescriptionMutation } from "../api/mutations";
import type { Ticket } from "../model/types";

/**
 * A ticket's description, in little: an icon after its title, then the description on hover or click, to read it, check
 * its tasks, or edit it.
 */
type TicketDescriptionMarkerProps = {
  /** With a description. */
  ticket: Ticket;
  /** Opens its edit modal, to edit the description. */
  onEdit: () => void;
};
const { ticket, onEdit }: TicketDescriptionMarkerProps = $props();

const label = $derived(`Description of ${ticket.title}`);
const description = $derived(ticket.description ?? "");
const progress = $derived(taskProgress(description));

let open = $state(false);

// Shown checked right away: tells if saving fails, then shows the saved description back
const setDescription = createSetTicketDescriptionMutation(() => ticket, {
  optimistic: true,
});
const onToggleTask = (task: Parameters<typeof toggleTask>[1]) => {
  const edit = toggleTask(description, task);
  if (!edit) return false;
  setDescription.mutate(
    description.slice(0, edit.from) + edit.insert + description.slice(edit.to),
  );
  return true;
};
</script>

<HoverCard bind:open {label} header="Description">
  {#snippet trigger(attributes)}
    <IconButton
      icon={IconBars3BottomLeft}
      {label}
      size="xs"
      hideTooltip
      {...attributes}
    />
  {/snippet}
  {#snippet children(scroller)}
    <MarkdownContent
      content={description}
      {onToggleTask}
      {scroller}
      size="sm"
    />
  {/snippet}
  {#snippet footer()}
    <Inline justify="between" gap="md">
      {#if progress.total > 0}
        <Text as="span" size="small" level="muted" tabular>
          {progress.done} of {progress.total} tasks done
        </Text>
      {/if}
      <Button
        variant="ghost"
        size="xs"
        iconEnd={IconArrowRight}
        class="ml-auto"
        onclick={() => {
          open = false;
          onEdit();
        }}
      >
        Edit description
      </Button>
    </Inline>
  {/snippet}
</HoverCard>
