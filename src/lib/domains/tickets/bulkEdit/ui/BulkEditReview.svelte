<script lang="ts">
import { onDestroy, tick } from "svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import Icon from "#shared/ui/atoms/Icon.svelte";
import ProgressBar from "#shared/ui/atoms/ProgressBar.svelte";
import Spinner from "#shared/ui/atoms/Spinner.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import IconArrowRight from "#shared/ui/icons/IconArrowRight.svelte";
import IconCheckCircle from "#shared/ui/icons/IconCheckCircle.svelte";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { formatTime } from "#shared/utils/timestamps.ts";
import type { Ticket } from "../../model/types";
import { countTickets } from "../../sync/model/messages";
import type { SprintName } from "../model/changes";
import {
  describeCompletion,
  describeLeaves,
  describeOutcome,
} from "../model/messages";
import type { BulkRun } from "../state/bulkRun.svelte";
import OptionPill from "./OptionPill.svelte";
import ReviewRow from "./ReviewRow.svelte";
import SprintNames from "./SprintNames.svelte";

/**
 * Tells the changes of a bulk edit for the user to confirm them, then writes them to Notion and tells what became of
 * each. To be mounted while shown only: it stops writing otherwise.
 */
type BulkEditReviewProps = {
  run: BulkRun;
  /** All those of the workspace. */
  sprints: readonly SprintName[];
  /** The user's name in Notion. */
  me?: string;
  /** Each time that it's done writing, or was stopped. */
  onWritten: () => void;
  onClose: () => void;
};
const {
  run,
  sprints: allSprints,
  me,
  onWritten,
  onClose,
}: BulkEditReviewProps = $props();

const { changes, same, unknown, option, sprint } = $derived(run.plan);
const leaves = $derived(describeLeaves(run.plan));
const completion = $derived(describeCompletion(run.plan));
const isOver = $derived(run.hasStarted && !run.isRunning);
/** Once over, only those that aren't as asked. */
const rows = $derived(
  isOver
    ? changes.filter(({ ticket }) => !run.done.includes(ticket.id))
    : changes,
);
const count = $derived(changes.length);

const title = $derived.by(() => {
  if (count === 0) return "Nothing to change";
  if (run.isRunning) return "Writing to Notion…";
  if (!isOver) return `Change ${countTickets(count)} in Notion?`;
  if (rows.length === 0) return `${countTickets(count)} updated in Notion`;
  return `${run.done.length} of ${countTickets(count)} updated in Notion`;
});

/** What screen readers say as it goes on. */
const said = $derived.by(() => {
  if (run.waitingUntil)
    return `Notion asks to wait: goes on at ${formatTime(run.waitingUntil)}`;
  return isOver ? title : "";
});

const noteOf = (id: (typeof run.done)[number]): string | null => {
  const state = run.stateOf(id);
  if (typeof state === "object") return describeOutcome(state, run.plan);
  return isOver ? "Not changed" : null;
};

/** The button that's shown last, whose place another one takes as it goes on. */
let main = $state<HTMLButtonElement>();
const focusMain = async () => {
  await tick();
  main?.focus();
};

const write = async () => {
  const over = run.start();
  void focusMain();
  await over;
  onWritten();
  await focusMain();
};

onDestroy(() => run.stop());
</script>

{#snippet arrow()}
  <Icon icon={IconArrowRight} size="xs" tone="neutral" />
  <VisuallyHidden>to</VisuallyHidden>
{/snippet}

{#snippet ticketsLeft(tickets: readonly Ticket[], label: string)}
  <ScrollArea contained fade {label} class="ml-3 max-h-40">
    <List items={tickets}>
      {#snippet item(ticket)}
        <ReviewRow {ticket} />
      {/snippet}
    </List>
  </ScrollArea>
{/snippet}

<Modal
  {title}
  bind:show={() => true, (shown) => !shown && onClose()}
  onCloseRequest={() => !run.isRunning}
>
  <Stack gap="md">
    {#if !run.hasStarted && count > 0}
      <Inline gap="lg" wrap>
        {#if option}
          <Inline as="span" gap="sm">
            <Text as="span" level="muted">{option.column.name} becomes</Text>
            <OptionPill option={option.to} size="body" />
          </Inline>
        {/if}
        {#if sprint}
          <Inline as="span" gap="sm">
            <Text as="span" level="muted">Sprint becomes</Text>
            <Text as="span">{sprint.to?.name ?? "none"}</Text>
          </Inline>
        {/if}
      </Inline>
    {/if}
    {#if run.isRunning}
      <Inline gap="md">
        <ProgressBar
          value={run.progress}
          max={run.total}
          label="Tickets written"
          class="flex-1"
        />
        <Text as="span" size="small" tabular>
          {run.progress} of {run.total}
        </Text>
      </Inline>
    {/if}
    <VisuallyHidden role="status">{said}</VisuallyHidden>
    {#if run.waitingUntil}
      <Text tone="warning" aria-hidden="true">{said}</Text>
    {/if}

    {#if rows.length > 0}
      <Card padding="none">
        <!-- Scrolls alone, with the buttons always in view -->
        <ScrollArea
          contained
          label="Tickets"
          class="max-h-[clamp(8rem,100dvh-24rem,28rem)]"
        >
          <List
            items={rows}
            itemKey={({ ticket }) => ticket.id}
            label={isOver ? "Not updated" : "To change"}
            divided
          >
            {#snippet item({ ticket, option: ofOption, sprints })}
              {@const state = run.stateOf(ticket.id)}
              <ReviewRow {ticket} {me} note={noteOf(ticket.id)}>
                {#if !run.hasStarted}
                  <Stack gap="xs" align="end">
                    {#if option && ofOption}
                      <Inline as="span" gap="sm" class="max-w-full">
                        <OptionPill option={ofOption.from} />
                        {@render arrow()}
                        <OptionPill option={option.to} />
                      </Inline>
                    {/if}
                    {#if sprints}
                      <Inline as="span" gap="sm" class="max-w-full">
                        <SprintNames sprints={sprints.from} all={allSprints} />
                        {@render arrow()}
                        <SprintNames sprints={sprints.to} all={allSprints} />
                      </Inline>
                    {/if}
                  </Stack>
                {:else if state === "running"}
                  <Spinner label="In progress" />
                {:else if run.done.includes(ticket.id)}
                  <Icon icon={IconCheckCircle} tone="success" label="Updated" />
                {/if}
              </ReviewRow>
            {/snippet}
          </List>
        </ScrollArea>
      </Card>
    {/if}

    {#if !run.hasStarted}
      {#if same.length > 0}
        <Collapse size="small" class="-mx-2">
          {#snippet heading()}
            {countTickets(same.length)} already {option && !sprint
              ? option.to.name
              : "as asked"}, left as is
          {/snippet}
          {@render ticketsLeft(same, "Already as asked")}
        </Collapse>
      {/if}
      {#if unknown.length > 0}
        <Collapse size="small" class="-mx-2">
          {#snippet heading()}
            {countTickets(unknown.length)} left as is: todai doesn't know their
            {[option?.column.name, sprint && "sprints"]
              .filter(Boolean)
              .join(" or their ")} yet
          {/snippet}
          <Text size="small" level="muted" class="mx-6 my-1">
            Notion tells it with the next refresh of the sprint or of the
            chantier.
          </Text>
          {@render ticketsLeft(unknown, "Left as is")}
        </Collapse>
      {/if}
      {#if completion}
        <Text level="muted">{completion}.</Text>
      {/if}
      {#if run.plan.keepsEnded}
        <Text level="muted">They also stay in their sprints that ended.</Text>
      {/if}
      {#if sprint?.isSingle && sprint.to}
        <Text level="muted">
          Notion only lets them have one sprint: it also replaces the ended ones.
        </Text>
      {/if}
      {#if leaves}
        <Text tone="warning">{leaves}.</Text>
      {/if}
    {/if}
  </Stack>
  {#snippet actions()}
    {#if run.isRunning}
      <Button
        bind:ref={main}
        variant="secondary"
        aria-label={run.isStopping ? "Stopping…" : undefined}
        pending={run.isStopping}
        onclick={() => run.stop()}
      >
        Stop
      </Button>
    {:else if isOver}
      {#if run.toRetry.length > 0}
        <Button variant="ghost" onclick={onClose}>Close</Button>
        <Button bind:ref={main} onclick={write}>Try again</Button>
      {:else}
        <Button bind:ref={main} onclick={onClose}>Close</Button>
      {/if}
    {:else if count === 0}
      <Button onclick={onClose}>Close</Button>
    {:else}
      <Button variant="ghost" onclick={onClose}>Cancel</Button>
      <Button onclick={write}>
        Write {count} {count === 1 ? "change" : "changes"} to Notion
      </Button>
    {/if}
  {/snippet}
</Modal>
