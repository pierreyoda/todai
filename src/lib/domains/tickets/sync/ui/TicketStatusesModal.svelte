<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { NotionColorDot } from "#core/integrations";
import Button from "#shared/ui/atoms/Button.svelte";
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import SortableList from "#shared/ui/organisms/SortableList.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import { createArrangeStatusesMutation } from "../api/mutations";
import { ticketStatusesQueryOptions } from "../api/queries";
import type { TicketStatus } from "../model/types";

/**
 * Arranges the statuses that the tickets of all the chantiers and sprints are sorted by, and picks those that are almost
 * done. To be mounted while shown only.
 */
type TicketStatusesModalProps = {
  /** Bindable. */
  show: boolean;
};
let { show = $bindable() }: TicketStatusesModalProps = $props();

const uid = $props.id();

const query = createQuery(() => ticketStatusesQueryOptions);
/** As changed here: `null` until then, to follow what's saved. */
let edited = $state<TicketStatus[] | null>(null);
const statuses = $derived(edited ?? query.data?.statuses ?? []);

const shownCount = $derived(
  statuses.filter(({ isHidden }) => !isHidden).length,
);
const allShown = $derived(shownCount === statuses.length);

const close = () => (show = false);
const arrange = createArrangeStatusesMutation({ onSuccess: close });

const toggle = (id: string) => {
  edited = statuses.map((status) =>
    status.id === id ? { ...status, isHidden: !status.isHidden } : status,
  );
};

const toggleAlmostDone = (id: string) => {
  edited = statuses.map((status) =>
    status.id === id
      ? { ...status, isAlmostDone: !status.isAlmostDone }
      : status,
  );
};

/** Shows them all, unless they already are: hides them all then. */
const toggleAll = () => {
  const isHidden = allShown;
  edited = statuses.map((status) => ({ ...status, isHidden }));
};

const submit = () => {
  if (arrange.isPending) return;
  if (!edited) {
    close();
    return;
  }
  const idsOf = (kept: TicketStatus[]) => kept.map(({ id }) => id);
  arrange.mutate({
    arrangement: {
      order: idsOf(edited),
      hidden: idsOf(edited.filter(({ isHidden }) => isHidden)),
    },
    almostDone: idsOf(edited.filter(({ isAlmostDone }) => isAlmostDone)),
  });
};
</script>

<Modal title="Statuses of the tickets" bind:show onSubmit={submit}>
  <Text level="muted">
    Sorted by status, the tickets of every chantier and sprint follow this
    order, without those of the unchecked ones. Tickets without a Notion status come last.
  </Text>
  <Text level="muted">
    The progress bars tell the tickets that are almost done apart from those in progress.
  </Text>
  <!-- Its checkbox above those of the list, past their handles -->
  <Inline
    gap="md"
    justify="between"
    class="mr-2 -mb-2 ml-[calc(--spacing(7.5)+1px)]"
  >
    <FieldCheckbox
      label="All statuses"
      checked={allShown}
      indeterminate={shownCount > 0 && !allShown}
      onchange={toggleAll}
    />
    <Text as="span" size="small" level="muted" tabular>
      {shownCount} of {statuses.length} shown
    </Text>
  </Inline>
  <!-- Scrolls alone, with what's around it always in view. Its padding is for the focus indicators and the drop markers -->
  <ScrollArea
    contained
    padding="xs"
    class="-m-1 max-h-[clamp(10rem,100dvh-28rem,36rem)]"
  >
    <SortableList
      items={statuses}
      itemTitle={({ name }) => name}
      onReorder={({ items }) => (edited = items)}
      gap="xs"
      label="Statuses"
    >
      {#snippet item(status, { handle, dragged })}
        {@const id = `${uid}-${status.id}`}
        {#snippet leading()}
          <Inline as="span" gap="sm">
            <Checkbox
              {id}
              checked={!status.isHidden}
              onchange={() => toggle(status.id)}
            />
            <NotionColorDot color={status.color} />
          </Inline>
        {/snippet}
        {#snippet title()}
          <Text
            as="span"
            size="control"
            level={status.isHidden ? "muted" : "strong"}
          >
            {status.name}
          </Text>
        {/snippet}
        <!-- As wide for all, so that they line up -->
        {#snippet stage()}
          {#if status.isFinished}
            <Text as="span" size="small" level="muted" class="w-27">
              Completed
            </Text>
          {:else}
            <FieldCheckbox
              aria-label={`Almost done: “${status.name}”`}
              checked={status.isAlmostDone}
              onchange={() => toggleAlmostDone(status.id)}
              class="w-27"
            >
              {#snippet label()}
                <Text
                  as="span"
                  size="small"
                  level={status.isAlmostDone ? "default" : "muted"}
                >
                  Almost done
                </Text>
              {/snippet}
            </FieldCheckbox>
          {/if}
        {/snippet}
        <ListItem
          as="div"
          variant="card"
          size="sm"
          for={id}
          {title}
          {leading}
          actions={stage}
          showActions
          {handle}
          {dragged}
        />
      {/snippet}
    </SortableList>
  </ScrollArea>
  {#if arrange.isError}
    <ErrorBanner
      title="Could not save the statuses"
      error={arrange.error}
      onDismiss={() => arrange.reset()}
    />
  {/if}
  {#snippet actions()}
    {#if query.data?.isArranged}
      <Button
        variant="ghost"
        class="mr-auto"
        disabled={arrange.isPending}
        onclick={() => arrange.mutate({ arrangement: null, almostDone: null })}
      >
        Reset to Notion's order
      </Button>
    {/if}
    <Button variant="ghost" onclick={close}>Cancel</Button>
    <Button type="submit" pending={arrange.isPending}>Save</Button>
  {/snippet}
</Modal>
