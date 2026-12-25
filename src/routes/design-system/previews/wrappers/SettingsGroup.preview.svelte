<script lang="ts">
import Badge from "#shared/ui/atoms/Badge.svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import IconTile from "#shared/ui/atoms/IconTile.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import SettingsGroup from "#shared/ui/wrappers/SettingsGroup.svelte";
import Specimen from "../../Specimen.svelte";
</script>

{#snippet leading()}
  <IconTile icon={IconUsers} />
{/snippet}

<Specimen title="With a hint and an action" stacked>
  <SettingsGroup
    title="People in the recap"
    hint="Each one gets a column."
  >
    {#snippet actions()}
      <Button variant="secondary" size="sm">See the recap</Button>
    {/snippet}
    <Text>Its settings</Text>
  </SettingsGroup>
</Specimen>

<Specimen title="With a logo and a state" stacked>
  <SettingsGroup title="Harbor" hint="3 members" {leading}>
    {#snippet actions()}
      <Badge tone="success" dot>Connected</Badge>
    {/snippet}
    <Text>Its settings</Text>
    {#snippet footer()}
      <Inline justify="end">
        <Button variant="secondary" size="sm">Leave</Button>
      </Inline>
    {/snippet}
  </SettingsGroup>
  <SettingsGroup title="Lighthouse" hint="Not reachable" tone="warning" {leading}>
    {#snippet actions()}
      <Badge tone="warning" dot>Needs attention</Badge>
    {/snippet}
  </SettingsGroup>
</Specimen>
