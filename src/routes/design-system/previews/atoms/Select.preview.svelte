<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Space, Up, Down", action: "Opens the menu of the system, on macOS" },
  { keys: "Letters", action: "Go to the option that starts with them" },
];
</script>

<script lang="ts">
  import Select from "#shared/ui/atoms/Select.svelte";
  import Specimen from "../../Specimen.svelte";

  const SIZES = ["xs", "sm", "md", "lg"] as const;
  const options = [
    { value: "sloop", label: "Sloop" },
    { value: "ketch", label: "Ketch" },
    { value: "yawl", label: "Yawl", disabled: true },
  ];
  let boat = $state<string | null>("ketch");
  let none = $state<string | null>(null);
</script>

<Specimen title="Sizes">
  {#each SIZES as size (size)}
    <Select
      {size}
      {options}
      bind:value={boat}
      class="w-40"
      aria-label="Size {size}"
    />
  {/each}
</Specimen>

<Specimen title="States">
  <Select
    {options}
    bind:value={none}
    placeholder="Pick a boat…"
    class="w-40"
    aria-label="Without a value"
  />
  <Select {options} value="sloop" invalid class="w-40" aria-label="Invalid" />
  <Select {options} value="sloop" disabled class="w-40" aria-label="Disabled" />
</Specimen>
