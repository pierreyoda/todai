<script lang="ts">
import Modal from "#shared/ui/Modal.svelte";
import {
  createAddTicketMutation,
  createUpdateTicketMutation,
} from "../api/mutations";
import TicketLinksEditor from "../links/ui/TicketLinksEditor.svelte";
import type { Ticket } from "../model/types";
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
</script>

<!-- An existing ticket's: large, for its description, saved before closing -->
<Modal
  bind:show
  size={existing ? "xl" : "lg"}
  onCloseRequest={existing ? saveBeforeClosing : undefined}
>
  {#snippet header()}
    {#if existing}
      Edit an existing ticket
    {:else}
      Create a new ticket
    {/if}
  {/snippet}
  {#if existing}
    <TicketForm
      data={{
        day: existing.day,
        title: existing.title,
        completed: existing.completed,
        urgent: existing.urgent,
        tagIds: existing.tagIds,
        assignee: existing.assignee,
      }}
      hint="The description and links save as you go · Update saves the rest"
      onSubmit={async ({ assignee, ...data }) => {
        // Only if it changed: the former one may have left the team, which it can't be assigned to anymore
        const changes = assignee === existing.assignee ? data : { ...data, assignee };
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
      onSubmit={({ day, title, tagIds, assignee }) =>
        createTicket.mutate({ planning: { day: day ?? undefined }, title, tagIds, assignee })}
    />
  {/if}
</Modal>
