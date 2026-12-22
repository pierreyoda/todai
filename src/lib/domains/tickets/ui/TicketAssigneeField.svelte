<script lang="ts">
import { createTeamMembers, MemberAvatar } from "#domains/team";
import {
  Dropdown,
  DropdownMenu,
  DropdownTrigger,
} from "#shared/ui/dropdown/index.ts";
import IconChevronUpDown from "#shared/ui/icons/IconChevronUpDown.svelte";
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
      <DropdownTrigger>
        {#snippet children(trigger)}
          <button
            type="button"
            {...trigger}
            class="picker"
            aria-describedby={labelId}
          >
            {#if assignee}
              <MemberAvatar name={members.nameOf(assignee)} />
              <span class="name">{members.nameOf(assignee)}</span>
            {:else}
              <span class="name nobody">Nobody</span>
            {/if}
            <IconChevronUpDown class="shrink-0 text-slate-400" />
          </button>
        {/snippet}
      </DropdownTrigger>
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

  /* As the text fields */
  .picker {
    @apply flex h-9 w-full cursor-pointer items-center gap-2 rounded-lg border border-white/10 bg-white/5 px-3 text-left hover:border-white/20;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .name {
    @apply min-w-0 flex-1 truncate text-sm/6 text-white;

    &.nobody {
      @apply text-slate-400;
    }
  }
</style>
