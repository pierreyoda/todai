<script lang="ts">
import { MemberAvatar } from "#domains/team";
import Button from "#shared/ui/Button.svelte";
import {
  Dropdown,
  DropdownDivider,
  DropdownItem,
  DropdownMenu,
  DropdownTrigger,
} from "#shared/ui/dropdown/index.ts";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import type { TicketAssigneeFilter } from "../state/ticketAssigneeFilter.svelte";
import TicketPanelAppliedFilter from "./TicketPanelAppliedFilter.svelte";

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
        <Button
          style="plain"
          size="xs"
          {...trigger}
          class="shrink-0 text-slate-400! hover:text-white!"
          title="Filter by assignee"
          aria-label="Filter by assignee"
        >
          <IconUsers />
        </Button>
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
    <TicketPanelAppliedFilter
      onDismiss={() => filter.pick(null)}
      class="gap-1.5 text-sm text-white"
    >
      {#if assignee}
        <MemberAvatar name={members.nameOf(assignee)} />
        <span>{members.nameOf(assignee)}</span>
      {:else}
        <span>Nobody</span>
      {/if}
      <span>(assignee)</span>
    </TicketPanelAppliedFilter>
  {/if}
{/if}
