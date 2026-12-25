<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter", action: "Starts the change, and saves it" },
  { keys: "Shift Enter", action: "Adds a line, if it can have some" },
  { keys: "Escape", action: "Cancels the change" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import EditableText from "#shared/ui/molecules/EditableText.svelte";
  import Specimen from "../../Specimen.svelte";

  let name = $state("Lighthouse");
  let note = $state("Painted in white\nand in red");
  let saved = $state(0);
</script>

<Specimen title="On one line" stacked>
  <EditableText
    as="h4"
    label="Name"
    bind:value={name}
    onCommit={() => saved++}
  />
  <Text role="status">Saved {saved} times</Text>
  <EditableText
    size="small"
    level="muted"
    weight="regular"
    label="Harbor"
    value="Another text style"
  />
  <EditableText disabled label="Fixed" value="Can't be changed" />
</Specimen>

<Specimen title="On some lines" stacked>
  <EditableText
    as="p"
    multiline
    size="body"
    level="default"
    weight="regular"
    label="Note"
    bind:value={note}
  />
</Specimen>
