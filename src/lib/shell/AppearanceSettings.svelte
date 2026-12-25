<script lang="ts">
import FieldRadio from "#shared/ui/molecules/FieldRadio.svelte";
import SettingsGroup from "#shared/ui/wrappers/SettingsGroup.svelte";
import SettingsPage from "#shared/ui/wrappers/SettingsPage.svelte";
import { theme } from "./themeState.svelte";

const THEMES = [
  {
    value: "system",
    label: "System",
    description: "Light or dark, as your computer.",
  },
  {
    value: "light",
    label: "Light",
    description: "Dark text on a light background.",
  },
  {
    value: "dark",
    label: "Dark",
    description: "Light text on a dark background.",
  },
] as const;
</script>

<SettingsPage title="Appearance">
  <SettingsGroup
    title="Theme"
    hint="Applies to all the workspaces on this computer."
  >
    <FieldRadio
      label="Theme"
      hideLabel
      variant="card"
      options={THEMES}
      bind:value={() => theme.choice, (choice) => theme.choose(choice)}
    />
  </SettingsGroup>
</SettingsPage>
