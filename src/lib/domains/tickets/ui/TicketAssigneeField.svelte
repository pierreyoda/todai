<script lang="ts">
import { createTeamMembers, MemberAvatar } from "#domains/team";
import DropdownSelect from "#shared/ui/molecules/DropdownSelect.svelte";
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

const labelId = $props.id();
const members = createTeamMembers();
</script>

{#if members.all.length > 0}
  <div class="field">
    <span id={labelId} class="label">Assignee</span>
    <Dropdown>
      <DropdownSelect none={!assignee} aria-describedby={labelId}>
        {#snippet leading()}
          {#if assignee}
            <MemberAvatar name={members.nameOf(assignee)} />
          {/if}
        {/snippet}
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
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .field {
    @apply flex flex-col gap-1.5;
  }

  /* As the fields' labels */
  .label {
    @apply text-sm/5 font-medium text-slate-300;
  }
</style>
