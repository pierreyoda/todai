<script lang="ts">
import { MemberAvatar } from "#domains/team";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import Chip from "#shared/ui/molecules/Chip.svelte";
import DropdownDivider from "#shared/ui/molecules/DropdownDivider.svelte";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import DropdownTrigger from "#shared/ui/molecules/DropdownTrigger.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
import type { TicketAssigneeFilter } from "../state/ticketAssigneeFilter.svelte";

/** Chooses whose tickets are shown, and tells it: nothing in a local workspace, which has no members. */
type TicketAssigneeFilterMenuProps = {
  filter: TicketAssigneeFilter;
};
const { filter }: TicketAssigneeFilterMenuProps = $props();

const { members } = $derived(filter);
const assignee = $derived(filter.applied?.assignee);
</script>

{#if members.all.length > 0}
  <Dropdown>
    <DropdownTrigger>
      {#snippet children(trigger)}
        <IconButton
          icon={IconUsers}
          label="Filter by assignee"
          size="sm"
          {...trigger}
          class="shrink-0"
        />
      {/snippet}
    </DropdownTrigger>
    <DropdownMenu keepOpenOnClick={false}>
      {#each members.all as { login } (login)}
        {@const picked = assignee === login}
        <DropdownItem
          checked={picked}
          onclick={() => filter.pick(picked ? null : { assignee: login })}
        >
          {members.nameOf(login)}{members.isMe(login) ? " (you)" : ""}
        </DropdownItem>
      {/each}
      <DropdownDivider />
      <DropdownItem
        checked={assignee === null}
        onclick={() =>
          filter.pick(assignee === null ? null : { assignee: null })}
      >
        Nobody
      </DropdownItem>
    </DropdownMenu>
  </Dropdown>
  {#if filter.applied}
    <Chip
      label={assignee ? members.nameOf(assignee) : "Nobody"}
      detail="(assignee)"
      leading={assignee ? avatar : undefined}
      size="md"
      onRemove={() => filter.pick(null)}
      removeLabel="Stop filtering by assignee"
    />
  {/if}
{/if}

{#snippet avatar()}
  {#if assignee}
    <MemberAvatar name={members.nameOf(assignee)} />
  {/if}
{/snippet}
