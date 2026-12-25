<script lang="ts">
import type { createTeamMembers } from "#domains/team";
import DropdownDivider from "#shared/ui/molecules/DropdownDivider.svelte";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import type { Ticket } from "../model/types";

/** In a menu: who to assign a ticket to, or nobody. */
type TicketAssigneeItemsProps = {
  members: ReturnType<typeof createTeamMembers>;
  assignee: Ticket["assignee"];
  disabled?: boolean;
  /** Called with another assignee only. */
  onPick: (assignee: Ticket["assignee"]) => void;
};
const { members, assignee, disabled, onPick }: TicketAssigneeItemsProps =
  $props();

const pick = (login: Ticket["assignee"]) => {
  if (login !== assignee) onPick(login);
};
</script>

{#each members.all as { login } (login)}
  <DropdownItem
    selected={assignee === login}
    {disabled}
    onclick={() => pick(login)}
  >
    {members.nameOf(login)}{members.isMe(login) ? " (you)" : ""}
  </DropdownItem>
{/each}
<DropdownDivider />
<DropdownItem
  selected={assignee === null}
  {disabled}
  onclick={() => pick(null)}
>
  Nobody
</DropdownItem>
