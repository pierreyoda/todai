<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import Surface from "#shared/ui/atoms/Surface.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import SettingsGroup from "#shared/ui/wrappers/SettingsGroup.svelte";
import SettingsPage from "#shared/ui/wrappers/SettingsPage.svelte";
import Toolbar from "#shared/ui/wrappers/Toolbar.svelte";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="A page of the settings" stacked>
  <Surface class="flex h-96">
    <SettingsPage
      title="Backups"
      intro="A backup keeps the tickets and the notes of a workspace as they were."
    >
      {#snippet toolbar()}
        <Toolbar label="Backups">
          {#snippet start()}
            <Text level="muted">3 backups</Text>
          {/snippet}
          {#snippet end()}
            <Button variant="secondary">Export a copy…</Button>
            <Button>Back up now</Button>
          {/snippet}
        </Toolbar>
      {/snippet}
      <SettingsGroup
        title="Automatic backups"
        hint="At most once a day, while the workspace is open."
      />
      <SettingsGroup title="Folder" hint="Where the backups are kept." />
    </SettingsPage>
  </Surface>
</Specimen>
