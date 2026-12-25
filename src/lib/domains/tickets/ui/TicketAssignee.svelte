<script lang="ts">
import { createPersonOf, PersonAvatar } from "#domains/people";
import { createTeamMembers, MemberAvatar } from "#domains/team";
import type { Ticket } from "../model/types";

/** Who a ticket is assigned to, as an avatar: nothing in a local workspace, even if it was in a team before. */
type TicketAssigneeProps = {
  assignee: NonNullable<Ticket["assignee"]>;
};
const { assignee }: TicketAssigneeProps = $props();

const members = createTeamMembers();
const personOf = createPersonOf();
const name = $derived(members.nameOf(assignee));
/** In the same color as everywhere else, if they're one of the people of the team. */
const person = $derived(personOf(assignee));
</script>

{#if members.all.length > 0}
  {#if person}
    <PersonAvatar person={{ ...person, name }} label={`Assigned to ${name}`} />
  {:else}
    <MemberAvatar {name} label={`Assigned to ${name}`} />
  {/if}
{/if}
