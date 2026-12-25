<script lang="ts">
import Kbd from "#shared/ui/atoms/Kbd.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="Pressed together">
  <Kbd keys="⌘F" />
  <Kbd keys="Esc" />
  <Kbd keys="⇧↵" />
</Specimen>

<Specimen title="One after the other"><Kbd keys={["G", "C"]} /></Specimen>

<Specimen title="In a text">
  <Text size="small" level="muted">
    <Kbd keys="⌘B" /> bold · <Kbd keys="Tab" /> indent
  </Text>
</Specimen>
