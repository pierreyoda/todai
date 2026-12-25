<script lang="ts">
import Divider from "#shared/ui/atoms/Divider.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="Horizontal" stacked>
  <Divider />
  <Divider strength="subtle" />
  <Divider label="Completed" />
</Specimen>

<Specimen title="Vertical">
  <Inline>
    <Text>Harbor</Text>
    <Divider orientation="vertical" />
    <Text>Lighthouse</Text>
    <Divider orientation="vertical" class="h-3 self-center" />
    <Text>Pier</Text>
  </Inline>
</Specimen>
