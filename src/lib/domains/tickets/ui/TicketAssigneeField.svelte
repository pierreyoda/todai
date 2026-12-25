<script lang="ts">
import { createTeamMembers, MemberAvatar } from "#domains/team";
import DropdownSelect from "#shared/ui/molecules/DropdownSelect.svelte";
import Field from "#shared/ui/molecules/Field.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
import type { Ticket } from "../model/types";
import TicketAssigneeItems from "./TicketAssigneeItems.svelte";

/** Who a ticket is assigned to, as a field of its form: nothing in a local workspace, which has no members. */
type TicketAssigneeFieldProps = {
  /** Bindable. */
  assignee: Ticket["assignee"];
};
let { assignee = $bindable() }: TicketAssigneeFieldProps = $props();

const members = createTeamMembers();
</script>

{#if members.all.length > 0}
  <Field label="Assignee">
    {#snippet children(control)}
      <Dropdown>
        <DropdownSelect
          {...control}
          none={!assignee}
          leading={assignee ? avatar : undefined}
        >
          {assignee ? members.nameOf(assignee) : "Nobody"}
        </DropdownSelect>
        <DropdownMenu keepOpenOnClick={false}>
          <TicketAssigneeItems
            {members}
            {assignee}
            onPick={(login) => (assignee = login)}
          />
        </DropdownMenu>
      </Dropdown>
    {/snippet}
  </Field>
{/if}

{#snippet avatar()}
  {#if assignee}
    <MemberAvatar name={members.nameOf(assignee)} />
  {/if}
{/snippet}
