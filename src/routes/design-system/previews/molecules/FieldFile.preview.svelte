<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Letters", action: "Types the path" },
  { keys: "Tab, then Enter", action: "Opens the dialog of the system" },
];
</script>

<script lang="ts">
  import FieldFile from "#shared/ui/molecules/FieldFile.svelte";
  import Specimen from "../../Specimen.svelte";

  let path = $state("");
  const pick = async () => "/harbor/lighthouse.sqlite3";
</script>

<Specimen title="Modes" stacked>
  <FieldFile
    label="Database"
    mode="save"
    placeholder="Where to create it"
    bind:value={path}
    onBrowse={pick}
  />
  <FieldFile label="Folder" mode="folder" value="/harbor" onBrowse={pick} />
  <FieldFile
    label="Chart"
    value="/harbor/reefs.txt"
    error="It no longer exists"
    onBrowse={pick}
  />
  <FieldFile label="Disabled" disabled onBrowse={pick} />
</Specimen>
