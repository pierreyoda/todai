<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Goes to its actions" },
  { keys: "Enter, Space", action: "Activates them, or opens its content" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
  import IconCheckCircle from "#shared/ui/icons/IconCheckCircle.svelte";
  import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
  import IconFlag from "#shared/ui/icons/IconFlag.svelte";
  import IconLink from "#shared/ui/icons/IconLink.svelte";
  import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
  import Banner from "#shared/ui/organisms/Banner.svelte";
  import Specimen from "../../Specimen.svelte";

  let shown = $state(true);
</script>

{#snippet move()}
  <Button variant="secondary" size="sm">Move all to today</Button>
{/snippet}
{#snippet connect()}
  <Button variant="secondary" size="sm" href="#settings">Open Integrations</Button>
{/snippet}
{#snippet gone()}
  <Button variant="ghost" size="sm">Keep it</Button>
  <ConfirmButton variant="ghost" size="sm">Delete it</ConfirmButton>
{/snippet}

<Specimen title="Offers" stacked>
  {#if shown}
    <Banner
      icon={IconCalendar}
      title="3 unfinished tickets"
      detail="from the last 7 days"
      collapsible
      actions={move}
      onDismiss={() => (shown = false)}
      dismissLabel="Hide until tomorrow"
    >
      <Text>Repaint the harbor</Text>
      <Text>Oil the lamp</Text>
    </Banner>
  {/if}
  <Banner
    icon={IconLink}
    title="See where your links stand"
    detail="Links work as they are: they open in your browser. Connect this workspace, and they also show where each one stands."
    stacked
    actions={connect}
  />
  <Banner
    icon={IconFlag}
    title="2 incomplete tickets"
    detail="left in Harbor"
    actions={move}
    error="Could not move them: the database is locked"
  />
</Specimen>

<Specimen title="Notices" stacked>
  <Banner
    size="sm"
    icon={IconFlag}
    title="Finished with 2 incomplete tickets"
    detail="they stay as they are"
  />
  <Banner
    size="sm"
    tone="warning"
    icon={IconExclamationTriangle}
    title="Its page isn't available anymore"
    detail="deleting it keeps its tickets"
    actions={gone}
  />
</Specimen>

<Specimen title="Tones" stacked>
  <Banner tone="info" icon={IconLink} title="A new version is ready" />
  <Banner tone="success" icon={IconCheckCircle} title="All is up to date" />
  <Banner
    tone="danger"
    icon={IconExclamationTriangle}
    title="The database can't be opened"
    detail="It was moved or deleted"
  />
</Specimen>
