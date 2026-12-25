<script lang="ts">
import Dot from "#shared/ui/atoms/Dot.svelte";
import DropdownSelect from "#shared/ui/molecules/DropdownSelect.svelte";
import Field from "#shared/ui/molecules/Field.svelte";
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

// svelte-ignore state_referenced_locally: never changes
const groups = createPlanningGroups(kind);
const selected = $derived(groups.find(value));
</script>

{#if groups.optionsFor(value).length > 0}
  <Field label={kind === "sprint" ? "Sprint" : "Chantier"}>
    {#snippet children(control)}
      <Dropdown>
        <DropdownSelect
          {...control}
          {disabled}
          {title}
          none={!selected}
          leading={selected?.color ? dot : undefined}
        >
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
    {/snippet}
  </Field>
{/if}

{#snippet dot()}<Dot color={selected?.color} />{/snippet}
