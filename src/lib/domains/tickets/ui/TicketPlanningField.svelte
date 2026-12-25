<script lang="ts">
import DropdownSelect from "#shared/ui/molecules/DropdownSelect.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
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
  /** Why, if so. */
  title?: string;
};
let {
  kind,
  value = $bindable(),
  disabled = false,
  title,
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
      <DropdownSelect
        {disabled}
        {title}
        none={!selected}
        aria-describedby={labelId}
      >
        {#snippet leading()}
          {#if selected?.color}
            <span class="color" style:background-color={selected.color}></span>
          {/if}
        {/snippet}
        {selected?.name ?? (kind === "sprint" ? "No sprint" : "No chantier")}
      </DropdownSelect>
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

  .color {
    @apply size-2.5 shrink-0 rounded-[3px];
  }
</style>
