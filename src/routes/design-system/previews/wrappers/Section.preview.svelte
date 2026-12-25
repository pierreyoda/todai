<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import Dot from "#shared/ui/atoms/Dot.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import Specimen from "../../Specimen.svelte";
</script>

{#snippet actions()}
  <Button variant="secondary" size="xs">Add a link</Button>
{/snippet}

{#snippet leading()}
  <Dot tone="info" />
{/snippet}

<Specimen title="Sizes of the title" stacked>
  <Section title="Next sprints" hint="Those that aren't started yet.">
    <Text>Its content</Text>
  </Section>
  <Section title="Links" level={3} {actions}>
    <Text>Its content</Text>
  </Section>
  <Section title="In progress" size="caption" count={4} {leading}>
    <Text>Its content</Text>
  </Section>
</Specimen>

<Specimen title="Under a line" stacked>
  <Section
    title="Synced tickets"
    hint="Their status in Notion completes them."
    level={3}
    divided
    {actions}
  >
    <Text>Its content</Text>
  </Section>
</Specimen>
