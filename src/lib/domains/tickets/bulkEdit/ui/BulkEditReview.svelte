<script lang="ts">
import { onDestroy, tick } from "svelte";
import Button from "#shared/ui/Button.svelte";
import IconArrowRight from "#shared/ui/icons/IconArrowRight.svelte";
import IconCheckCircle from "#shared/ui/icons/IconCheckCircle.svelte";
import IconSpinner from "#shared/ui/icons/IconSpinner.svelte";
import Modal from "#shared/ui/Modal.svelte";
import { formatTime } from "#shared/utils/timestamps.ts";
import { countTickets } from "../../sync/model/messages";
import { describeCompletion, describeOutcome } from "../model/messages";
import type { BulkRun } from "../state/bulkRun.svelte";
import OptionPill from "./OptionPill.svelte";
import ReviewRow from "./ReviewRow.svelte";

/**
 * Tells the changes of a bulk edit for the user to confirm them, then writes them to Notion and tells what became of
 * each. To be mounted while shown only: it stops writing otherwise.
 */
type BulkEditReviewProps = {
  run: BulkRun;
  /** The user's name in Notion. */
  me?: string;
  /** Each time that it's done writing, or was stopped. */
  onWritten: () => void;
  onClose: () => void;
};
const { run, me, onWritten, onClose }: BulkEditReviewProps = $props();

const { changes, same, unknown, to, column } = $derived(run.plan);
const isOver = $derived(run.hasStarted && !run.isRunning);
/** Once over, only those that don't have the option. */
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

const noteOf = (id: (typeof run.done)[number]): string | null => {
  const state = run.stateOf(id);
  if (typeof state === "object") return describeOutcome(state);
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

<Modal
  bind:show={() => true, (shown) => !shown && onClose()}
  onCloseRequest={() => !run.isRunning}
>
  {#snippet header()}
    {title}
  {/snippet}
  <div class="content">
    {#if !run.hasStarted && count > 0}
      <p class="becomes">
        {column.name} becomes <OptionPill option={to} />
      </p>
    {/if}
    {#if run.isRunning}
      <div class="progress">
        <div
          class="track"
          role="progressbar"
          aria-label="Tickets written"
          aria-valuemin="0"
          aria-valuemax={run.total}
          aria-valuenow={run.progress}
        >
          <span style:width={`${(run.progress / run.total) * 100}%`}></span>
        </div>
        <span class="tabular-nums">{run.progress} of {run.total}</span>
      </div>
    {/if}
    <p class={["said", !run.waitingUntil && "sr-only"]} role="status">
      {#if run.waitingUntil}
        Notion asks to wait: goes on at {formatTime(run.waitingUntil)}
      {:else if isOver}
        {title}
      {/if}
    </p>

    {#if rows.length > 0}
      <ul class="rows" aria-label={isOver ? "Not updated" : "To change"}>
        {#each rows as { ticket, from } (ticket.id)}
          {@const state = run.stateOf(ticket.id)}
          <ReviewRow {ticket} {me} note={noteOf(ticket.id)}>
            {#if !run.hasStarted}
              <OptionPill option={from} />
              <IconArrowRight class="size-3.5 shrink-0 text-slate-400" />
              <span class="sr-only">to</span>
              <OptionPill option={to} />
            {:else if state === "running"}
              <IconSpinner class="animate-spin text-slate-300" />
              <span class="sr-only">In progress</span>
            {:else if run.done.includes(ticket.id)}
              <IconCheckCircle class="text-green-400" />
              <span class="sr-only">Updated</span>
            {/if}
          </ReviewRow>
        {/each}
      </ul>
    {/if}

    {#if !run.hasStarted}
      {#if same.length > 0}
        <details class="apart">
          <summary>
            {countTickets(same.length)} already {to.name}, left as is
          </summary>
          <ul>
            {#each same as ticket (ticket.id)}
              <ReviewRow {ticket} />
            {/each}
          </ul>
        </details>
      {/if}
      {#if unknown.length > 0}
        <details class="apart">
          <summary>
            {countTickets(unknown.length)} left as is: todai doesn't know their
            {column.name} yet
          </summary>
          <p class="hint">
            Notion tells it with the next refresh of the sprint or of the
            chantier.
          </p>
          <ul>
            {#each unknown as ticket (ticket.id)}
              <ReviewRow {ticket} />
            {/each}
          </ul>
        </details>
      {/if}
      {@const completion = describeCompletion(run.plan)}
      {#if completion}
        <p class="hint">{completion}.</p>
      {/if}
    {/if}
  </div>
  {#snippet actions()}
    {#if run.isRunning}
      <Button
        bind:ref={main}
        style="outline"
        aria-disabled={run.isStopping}
        onclick={() => run.stop()}
      >
        {run.isStopping ? "Stopping…" : "Stop"}
      </Button>
    {:else if isOver}
      {#if run.toRetry.length > 0}
        <Button style="plain" onclick={onClose}>Close</Button>
        <Button bind:ref={main} onclick={write}>Try again</Button>
      {:else}
        <Button bind:ref={main} onclick={onClose}>Close</Button>
      {/if}
    {:else if count === 0}
      <Button onclick={onClose}>Close</Button>
    {:else}
      <Button style="plain" onclick={onClose}>Cancel</Button>
      <Button onclick={write}>
        Write {count} {count === 1 ? "change" : "changes"} to Notion
      </Button>
    {/if}
  {/snippet}
</Modal>

<style lang="postcss">
  @reference "tailwindcss";

  .content {
    @apply flex flex-col gap-3;
  }

  .becomes {
    @apply flex items-center gap-1.5 text-slate-400;
  }

  .progress {
    @apply flex items-center gap-3 text-xs/5 text-slate-300;
  }

  .track {
    @apply h-1.5 flex-1 overflow-hidden rounded-full bg-white/10;

    > span {
      @apply block h-full rounded-full bg-pink-400 transition-[width] duration-300 motion-reduce:transition-none;
    }
  }

  .said {
    @apply text-amber-200;
  }

  /* Scrolls alone, with the buttons always in view */
  .rows {
    @apply max-h-[clamp(8rem,100dvh-24rem,28rem)] overflow-y-auto overscroll-contain rounded-lg bg-white/3 px-3 ring-1 ring-white/10 ring-inset;
  }

  .apart {
    @apply text-slate-400;

    > summary {
      @apply cursor-pointer rounded-sm hover:text-slate-200;
      @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
    }

    > ul {
      @apply mt-1 max-h-40 overflow-y-auto overscroll-contain pl-4;
    }
  }

  .hint {
    @apply text-slate-400;
  }
</style>
