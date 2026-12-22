<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { attachDraggable, attachDroppable } from "@thisux/sveltednd";
import { NotionColorDot } from "#core/integrations";
import Button from "#shared/ui/Button.svelte";
import ErrorBanner from "#shared/ui/ErrorBanner.svelte";
import IconGripVertical from "#shared/ui/icons/IconGripVertical.svelte";
import Modal from "#shared/ui/Modal.svelte";
import { reorderTickets } from "../../model/order";
import { createArrangeStatusesMutation } from "../api/mutations";
import { ticketStatusesQueryOptions } from "../api/queries";
import type { TicketStatus } from "../model/types";

/** Arranges the statuses that the tickets of all the chantiers are sorted by. To be mounted while shown only. */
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

const close = () => (show = false);
const arrange = createArrangeStatusesMutation({ onSuccess: close });

const toggle = (id: string) => {
  edited = statuses.map((status) =>
    status.id === id ? { ...status, isHidden: !status.isHidden } : status,
  );
};

const onsubmit = (event: SubmitEvent) => {
  event.preventDefault();
  if (arrange.isPending) return;
  if (!edited) {
    close();
    return;
  }
  arrange.mutate({
    order: edited.map(({ id }) => id),
    hidden: edited.filter(({ isHidden }) => isHidden).map(({ id }) => id),
  });
};
</script>

<Modal bind:show>
  {#snippet header()}
    Statuses of the tickets
  {/snippet}
  <form id={formId} class="form" {onsubmit}>
    <p class="intro">
      Sorted by status, the tickets of every chantier follow this order, without
      those of the unchecked ones. Tickets without a Notion status come last.
    </p>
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
        </li>
      {/each}
    </ul>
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
        style="plain"
        class="mr-auto"
        disabled={arrange.isPending}
        onclick={() => arrange.mutate(null)}
      >
        Reset to Notion's order
      </Button>
    {/if}
    <Button style="plain" onclick={close}>Cancel</Button>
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

  .statuses {
    @apply flex flex-col gap-1;
  }

  .status {
    @apply relative flex items-center gap-1 rounded-lg bg-white/3 pr-3 pl-1 ring-1 ring-white/10 ring-inset;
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

  .name {
    @apply min-w-0 flex-1 truncate text-sm/5 text-white;
    .hidden-status & {
      @apply text-slate-500;
    }
  }
</style>
