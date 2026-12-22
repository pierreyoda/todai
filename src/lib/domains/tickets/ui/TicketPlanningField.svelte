<script lang="ts">
import {
  Dropdown,
  DropdownMenu,
  DropdownTrigger,
} from "#shared/ui/dropdown/index.ts";
import IconChevronUpDown from "#shared/ui/icons/IconChevronUpDown.svelte";
import type { PlanningGroupKind } from "../model/types";
import {
  createPlanningGroups,
  type PlanningGroup,
} from "../state/planningGroups.svelte";
import TicketPlanningItems from "./TicketPlanningItems.svelte";

/** The sprint, or the chantier, of a ticket, as a field of its form: nothing while there's none to choose. */
type TicketPlanningFieldProps = {
  kind: PlanningGroupKind;
  /** Bindable. */
  value: PlanningGroup["id"] | null;
  /** Only shows it. */
  disabled?: boolean;
};
let {
  kind,
  value = $bindable(),
  disabled = false,
}: TicketPlanningFieldProps = $props();

const labelId = $props.id();
// svelte-ignore state_referenced_locally: never changes
const groups = createPlanningGroups(kind);
const selected = $derived(groups.find(value));
</script>

{#if groups.optionsFor(value).length > 0}
  <div class="field">
    <span id={labelId} class="label">
      {kind === "sprint" ? "Sprint" : "Chantier"}
    </span>
    <Dropdown>
      <DropdownTrigger>
        {#snippet children(trigger)}
          <button
            type="button"
            {...trigger}
            {disabled}
            class="picker"
            aria-describedby={labelId}
          >
            {#if selected?.color}
              <span class="color" style:background-color={selected.color}></span>
            {/if}
            <span class={["name", !selected && "none"]}>
              {selected?.name ??
                (kind === "sprint" ? "No sprint" : "No chantier")}
            </span>
            {#if !disabled}
              <IconChevronUpDown class="shrink-0 text-slate-400" />
            {/if}
          </button>
        {/snippet}
      </DropdownTrigger>
      <DropdownMenu keepOpenOnClick={false}>
        <TicketPlanningItems
          {kind}
          {groups}
          selected={value}
          onPick={(group) => (value = group?.id ?? null)}
        />
      </DropdownMenu>
    </Dropdown>
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  /* As `TicketAssigneeField` */
  .field {
    @apply flex flex-col gap-1.5;
  }

  .label {
    @apply text-sm/5 font-medium text-slate-300;
  }

  .picker {
    @apply flex h-9 w-full cursor-pointer items-center gap-2 rounded-lg border border-white/10 bg-white/5 px-3 text-left enabled:hover:border-white/20 disabled:cursor-default disabled:opacity-70;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .color {
    @apply size-2.5 shrink-0 rounded-[3px];
  }

  .name {
    @apply min-w-0 flex-1 truncate text-sm/6 text-white;

    &.none {
      @apply text-slate-400;
    }
  }
</style>
