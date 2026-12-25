<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { attachDraggable, attachDroppable, dndState } from "@thisux/sveltednd";
import { NotionColorDot } from "#core/integrations";
import Button from "#shared/ui/atoms/Button.svelte";
import IconGripVertical from "#shared/ui/icons/IconGripVertical.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import { reorderTickets } from "../../model/order";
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

const formId = $props.id();
const DROP_GROUP = "ticket-statuses";
type DraggedStatus = Pick<TicketStatus, "id">;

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

/** With the pointer, the list scrolls near its edges. With the keyboard, it has to follow where the status is moved. */
const movedByKeyboard = $derived(dndState.dragInput === "keyboard");
$effect(() => {
  if (movedByKeyboard)
    dndState.targetElement?.scrollIntoView({ block: "nearest" });
});

const onsubmit = (event: SubmitEvent) => {
  event.preventDefault();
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

<!-- The pointer may rest on the list: scrolling it with the keyboard mustn't make the status it's then over the target -->
<svelte:window
  onpointermovecapture={(event) => {
    if (movedByKeyboard) event.stopPropagation();
  }}
/>

<Modal bind:show>
  {#snippet header()}
    Statuses of the tickets
  {/snippet}
  <form id={formId} class="form" {onsubmit}>
    <p class="intro">
      Sorted by status, the tickets of every chantier and sprint follow this
      order, without those of the unchecked ones. Tickets without a Notion status come last.
    </p>
    <p class="intro">
      The progress bars tell the tickets that are almost done apart from those in progress.
    </p>
    <label class="choice all">
      <input
        type="checkbox"
        checked={allShown}
        indeterminate={shownCount > 0 && !allShown}
        onchange={toggleAll}
      />
      <span class="name">All statuses</span>
      <span class="count">{shownCount} of {statuses.length} shown</span>
    </label>
    <div class="scroll-area">
      <ul class="statuses" aria-label="Statuses">
        {#each statuses as status (status.id)}
          <li
            class={["status", status.isHidden && "hidden-status"]}
            {@attach attachDroppable<DraggedStatus>(() => ({
              container: status.id,
              containerGroup: DROP_GROUP,
              attributes: { dragOverClass: "drop-target" },
              callbacks: {
                onDrop: ({ draggedItem, dropPosition }) => {
                  if (dropPosition)
                    edited = reorderTickets(
                      statuses,
                      draggedItem.id,
                      status.id,
                      dropPosition,
                    );
                },
              },
            }))}
          >
            <!-- Focusable, to move it with the keyboard (Space, arrows, Space) -->
            <span
              class="handle"
              role="button"
              tabindex="0"
              aria-label={`Reorder “${status.name}”`}
              title="Drag to reorder"
              {@attach attachDraggable<DraggedStatus>(() => ({
                container: status.id,
                containerGroup: DROP_GROUP,
                dragData: { id: status.id, title: status.name },
                keyboard: true,
                attributes: { draggingClass: "grabbed" },
              }))}
            >
              <IconGripVertical class="size-5" />
            </span>
            <label class="choice">
              <input
                type="checkbox"
                checked={!status.isHidden}
                onchange={() => toggle(status.id)}
              />
              <NotionColorDot color={status.color} />
              <span class="name">{status.name}</span>
            </label>
            {#if status.isFinished}
              <span class="stage">Completed</span>
            {:else}
              <label class={["stage", status.isAlmostDone && "picked"]}>
                <input
                  type="checkbox"
                  aria-label={`Almost done: “${status.name}”`}
                  checked={status.isAlmostDone}
                  onchange={() => toggleAlmostDone(status.id)}
                />
                Almost done
              </label>
            {/if}
          </li>
        {/each}
      </ul>
    </div>
    {#if arrange.isError}
      <ErrorBanner
        title="Could not save the statuses"
        error={arrange.error}
        onDismiss={() => arrange.reset()}
      />
    {/if}
  </form>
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
    <Button type="submit" form={formId} disabled={arrange.isPending}>
      Save
    </Button>
  {/snippet}
</Modal>

<style lang="postcss">
  @reference "tailwindcss";

  .form {
    @apply flex flex-col gap-4;
  }

  .intro {
    @apply text-sm/6 text-slate-400;
  }

  /*
   * Scrolls alone, with what's around it always in view. Its padding is for the outlines and the drop markers. Not the
   * list itself: dragging near an edge wouldn't scroll it from between two statuses.
   */
  .scroll-area {
    @apply -m-1 max-h-[clamp(10rem,100dvh-28rem,36rem)] overflow-y-auto overscroll-contain p-1;
  }

  .statuses {
    @apply flex flex-col gap-1;
  }

  .status {
    @apply relative flex scroll-my-1 items-center gap-1 rounded-lg bg-white/3 pr-3 pl-1 ring-1 ring-white/10 ring-inset;
  }

  /* As in the lists of tickets: centered in the gap */
  .status:global(.drop-before)::before,
  .status:global(.drop-after)::after {
    @apply h-0.5 rounded-full bg-pink-400;
  }
  .status:global(.drop-before)::before {
    @apply -top-0.75;
  }
  .status:global(.drop-after)::after {
    @apply -bottom-0.75;
  }

  .handle {
    @apply flex h-8 w-6 shrink-0 cursor-grab items-center justify-center rounded-md text-slate-500 hover:text-slate-200;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .choice {
    @apply flex min-w-0 flex-1 cursor-pointer items-center gap-2.5 py-2;

    input {
      @apply size-4 shrink-0 accent-pink-500;
    }
  }

  /* As wide for all, so that they line up */
  .stage {
    @apply flex w-27 shrink-0 items-center gap-2 py-2 text-xs/5 text-slate-400;

    input {
      @apply size-3.5 shrink-0 accent-pink-500;
    }
  }

  label.stage {
    @apply cursor-pointer hover:text-slate-200;

    &.picked {
      @apply text-slate-200;
    }
  }

  /* Its checkbox above those of the list, past their handles */
  .all {
    @apply -mb-2 flex-none pr-3 pl-8;
  }

  .count {
    @apply shrink-0 text-xs text-slate-400 tabular-nums;
  }

  .name {
    @apply min-w-0 flex-1 truncate text-sm/5 text-white;
    .hidden-status & {
      @apply text-slate-500;
    }
  }
</style>
