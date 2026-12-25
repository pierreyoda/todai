<script lang="ts">
import ShortcutHint from "#shared/ui/molecules/ShortcutHint.svelte";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="Shortcuts">
  <ShortcutHint keys="⌘B" label="bold" />
  <ShortcutHint keys="Tab" label="indent" />
  <ShortcutHint keys={["G", "T"]} label="goes to today" />
</Specimen>
