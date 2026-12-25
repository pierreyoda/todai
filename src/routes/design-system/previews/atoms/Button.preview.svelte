<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Activates the button" },
  { keys: "Enter", action: "Opens the link" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
  import IconPlus from "#shared/ui/icons/IconPlus.svelte";
  import Specimen from "../../Specimen.svelte";

  const VARIANTS = ["primary", "secondary", "ghost", "danger"] as const;
  const SIZES = ["xs", "sm", "md", "lg"] as const;
  let count = $state(0);
</script>

<Specimen title="Variants">
  {#each VARIANTS as variant (variant)}
    <Button {variant} onclick={() => count++}>{variant}</Button>
  {/each}
  <Button variant="secondary" tone="danger" onclick={() => count++}>Leave</Button>
  <Button variant="ghost" tone="danger" onclick={() => count++}>Disconnect</Button>
  <Text as="span" role="status">Pressed {count} times</Text>
</Specimen>

<Specimen title="Sizes">
  {#each SIZES as size (size)}
    <Button {size} variant="secondary" icon={IconPlus}>{size}</Button>
  {/each}
</Specimen>

<Specimen title="States">
  <Button disabled>Disabled</Button>
  <Button pending onclick={() => count++}>Pending</Button>
  <Button variant="secondary" iconEnd={IconCalendar}>With an icon</Button>
  <Button variant="secondary" href="#calendar">A link</Button>
</Specimen>
