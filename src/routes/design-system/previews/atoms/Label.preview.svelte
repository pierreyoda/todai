<script lang="ts">
import Input from "#shared/ui/atoms/Input.svelte";
import Label from "#shared/ui/atoms/Label.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import Specimen from "../../Specimen.svelte";

const id = $props.id();
</script>

<Specimen title="With its control">
  <Stack gap="xs">
    <Label for="{id}-name">Name</Label>
    <Input id="{id}-name" />
  </Stack>
  <Stack gap="xs">
    <Label for="{id}-day" required>Day</Label>
    <Input id="{id}-day" required />
  </Stack>
</Specimen>

<Specimen title="For screen readers only">
  <Label for="{id}-search" hidden>Search</Label>
  <Input id="{id}-search" placeholder="Search" />
</Specimen>
