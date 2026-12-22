<script lang="ts">
import { save } from "@tauri-apps/plugin-dialog";
import Button from "#shared/ui/Button.svelte";
import FieldText from "#shared/ui/FieldText.svelte";
import IconMagnifyingGlass from "#shared/ui/icons/IconMagnifyingGlass.svelte";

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

const pickFilePath = async () => {
  if (path) return;
  picking = true;
  const picked = await save({
    defaultPath: `${name || "workspace"}.sqlite3`,
    filters: [{ name: "Todai Workspace", extensions: ["sqlite3"] }],
    canCreateDirectories: true,
  });
  picking = false;
  if (!picked) return;
  path = picked;
};
</script>

<!-- Bottom-aligned, so that the button lines up with the input rather than with its label -->
<div class="flex items-end gap-2">
  <FieldText bind:value={path} label="Database file path" />
  <Button
    size="xl"
    color="amber"
    disabled={picking}
    aria-label="Choose where to create it"
    onclick={pickFilePath}
  >
    <IconMagnifyingGlass />
  </Button>
</div>
