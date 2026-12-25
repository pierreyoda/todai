<script lang="ts">
import Badge from "#shared/ui/atoms/Badge.svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import IconTile from "#shared/ui/atoms/IconTile.svelte";
import Surface from "#shared/ui/atoms/Surface.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import PageHeader from "#shared/ui/wrappers/PageHeader.svelte";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="With a subtitle and actions" stacked>
  <PageHeader title="Sprints" subtitle="The tickets of the team, week by week">
    {#snippet actions()}
      <Button variant="secondary">Import from Notion</Button>
      <Button icon={IconPlus}>New sprint</Button>
    {/snippet}
  </PageHeader>
</Specimen>

<Specimen title="Opened from another page" stacked>
  <PageHeader
    title="Note"
    back={{ href: "#calendar", label: "Calendar" }}
    meta="Monday, June 2"
  >
    {#snippet actions()}
      <Text as="span" size="small" level="muted">Saved</Text>
    {/snippet}
  </PageHeader>
</Specimen>

{#snippet divided()}
  <PageHeader title="Lighthouse: the whole renovation of the lamp" divided>
    {#snippet aside()}
      <IconTile icon={IconFlag} size="lg" />
    {/snippet}
    {#snippet meta()}
      <Badge tone="info">In progress</Badge>
    {/snippet}
    {#snippet actions()}
      <Button variant="secondary" size="sm">Edit</Button>
    {/snippet}
    {#snippet details()}
      <Text as="span">June 2 to June 13</Text>
      <Text as="span" level="muted">4 tickets left</Text>
    {/snippet}
    <Text level="muted">The lamp turns again, and it is seen from further.</Text>
  </PageHeader>
{/snippet}

<Specimen title="Above the content of a page" stacked>
  <Surface>{@render divided()}</Surface>
</Specimen>

<Specimen title="In a narrow window" stacked>
  <Surface class="w-96">{@render divided()}</Surface>
</Specimen>
