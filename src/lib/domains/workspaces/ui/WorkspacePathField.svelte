<script lang="ts">
import { save } from "@tauri-apps/plugin-dialog";
import FieldFile from "#shared/ui/molecules/FieldFile.svelte";

/** Where to create the database of a new workspace. */
type WorkspacePathFieldProps = {
  /** Bindable. */
  path: string;
  /** The workspace's, which its file is named after by default. */
  name: string;
  /** Bindable: whether the system's dialog is open. */
  picking?: boolean;
};
let {
  path = $bindable(),
  name,
  picking = $bindable(false),
}: WorkspacePathFieldProps = $props();

const pickFilePath = () =>
  save({
    // From the current one, if any
    defaultPath: path || `${name || "workspace"}.sqlite3`,
    filters: [{ name: "Todai Workspace", extensions: ["sqlite3"] }],
    canCreateDirectories: true,
  });
</script>

<FieldFile
  bind:value={path}
  bind:browsing={picking}
  mode="save"
  label="Database file path"
  browseLabel="Choose where to create it"
  onBrowse={pickFilePath}
/>
