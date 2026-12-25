<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import Toolbar from "#shared/ui/wrappers/Toolbar.svelte";
import Specimen from "../../Specimen.svelte";
</script>

{#snippet start()}
  <Button variant="secondary" size="sm">Sort</Button>
  <Button variant="secondary" size="sm">Filter</Button>
{/snippet}

{#snippet end()}
  <IconButton icon={IconArrowPath} label="Refresh" />
  <Button size="sm" icon={IconPlus}>New ticket</Button>
{/snippet}

<Specimen title="At both ends" stacked>
  <Toolbar label="Tickets" {start} {end} />
</Specimen>

<Specimen title="With something in between" stacked>
  <Toolbar label="Harbor" {start} {end}>
    <Text level="muted">12 tickets</Text>
  </Toolbar>
</Specimen>

<Specimen title="Narrow" stacked>
  <Toolbar label="Lighthouse" {start} {end} class="w-64" />
</Specimen>

<Specimen title="Raised" stacked>
  <Toolbar label="Beacon" {start} {end} raised />
</Specimen>
