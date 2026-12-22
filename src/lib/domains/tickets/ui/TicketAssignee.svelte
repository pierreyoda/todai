<script lang="ts">
import { createTeamMembers, MemberAvatar } from "#domains/team";
import type { Ticket } from "../model/types";

/** Who a ticket is assigned to, as an avatar: nothing in a local workspace, even if it was in a team before. */
type TicketAssigneeProps = {
  assignee: NonNullable<Ticket["assignee"]>;
};
const { assignee }: TicketAssigneeProps = $props();

const members = createTeamMembers();
const name = $derived(members.nameOf(assignee));
</script>

{#if members.all.length > 0}
  <MemberAvatar {name} label={`Assigned to ${name}`} />
{/if}
