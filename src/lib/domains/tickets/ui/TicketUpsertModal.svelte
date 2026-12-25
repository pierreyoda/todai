<script lang="ts">
import { dateToTodaiDate } from "#core/time";
import Modal from "#shared/ui/organisms/Modal.svelte";
import {
  createAddTicketMutation,
  createUpdateTicketMutation,
} from "../api/mutations";
import { openLink } from "../links/api/openLink";
import TicketLinksEditor from "../links/ui/TicketLinksEditor.svelte";
import type { Ticket } from "../model/types";
import { tellTicketOpened } from "../state/openedTickets";
import { createPlanningGroups } from "../state/planningGroups.svelte";
import { isSprintLocked, pageLinkOf } from "../sync/model/synced";
import TicketDescriptionField from "./TicketDescriptionField.svelte";
import TicketForm from "./TicketForm.svelte";

type TicketUpsertModalProps = {
  /** Bindable. */
  show: boolean;
} & (
  | {
      existing: Ticket;
      /** Whether to focus its description's editor once shown, e.g. when opened to edit it. */
      focusDescription?: boolean;
    }
  | {
      existing?: never;
      focusDescription?: never;
    }
);
let {
  show = $bindable(),
  existing,
  focusDescription = false,
}: TicketUpsertModalProps = $props();

let descriptionField = $state<ReturnType<typeof TicketDescriptionField>>();
/** Whether to close it, once its ticket's description is saved. */
const saveBeforeClosing = () =>
  descriptionField ? descriptionField.saveBeforeLeaving() : true;

const close = () => (show = false);
const createTicket = createAddTicketMutation({ onSuccess: close });
const updateTicket = createUpdateTicketMutation({ onSuccess: close });
const sprints = createPlanningGroups("sprint");
const pageUrl = $derived(existing && pageLinkOf(existing)?.url);

const openedId = $derived(show ? existing?.id : undefined);
$effect(() => {
  if (openedId) tellTicketOpened(openedId);
});
</script>

<!-- An existing ticket's: large, for its description, saved before closing -->
<Modal
  title={existing ? "Edit an existing ticket" : "Create a new ticket"}
  bind:show
  size={existing ? "xl" : "lg"}
  onCloseRequest={existing ? saveBeforeClosing : undefined}
>
  {#if existing}
    <TicketForm
      data={{
        day: existing.day,
        sprintId: existing.sprintId,
        chantierId: existing.chantierId,
        title: existing.title,
        completed: existing.completed,
        urgent: existing.urgent,
        tagIds: existing.tagIds,
        assignee: existing.assignee,
      }}
      hint="The description and links save as you go · Update saves the rest"
      synced={existing.notion
        ? {
            onOpen: pageUrl ? () => openLink(pageUrl) : undefined,
            isSprintLocked: isSprintLocked(
              existing,
              sprints.find(existing.sprintId)?.endDay,
              dateToTodaiDate(new Date()),
            ),
          }
        : undefined}
      onSubmit={async ({ assignee, sprintId, chantierId, title, completed, ...data }) => {
        // These only if they changed: the former ones may be gone (e.g. a member who left the team, a deleted sprint),
        // which a ticket can't be given anymore
        const changes = {
          ...data,
          // They come from Notion, where they may have changed since
          ...(!existing.notion && { title, completed }),
          ...(assignee !== existing.assignee && { assignee }),
          ...(sprintId !== existing.sprintId && { sprintId }),
          ...(chantierId !== existing.chantierId && { chantierId }),
        };
        // Closed once updated: its description is saved first
        if (await saveBeforeClosing()) updateTicket.mutate({ ticket: existing, changes });
      }}
    >
      {#snippet main()}
        <TicketDescriptionField
          bind:this={descriptionField}
          ticket={existing}
          autofocus={focusDescription}
        />
      {/snippet}
      {#snippet fields()}
        <TicketLinksEditor ticket={existing} />
      {/snippet}
    </TicketForm>
  {:else}
    <TicketForm
      onSubmit={({ day, sprintId, chantierId, title, tagIds, assignee }) =>
        createTicket.mutate({
          planning: {
            day: day ?? undefined,
            sprintId: sprintId ?? undefined,
            chantierId: chantierId ?? undefined,
          },
          title,
          tagIds,
          assignee,
        })}
    />
  {/if}
</Modal>
