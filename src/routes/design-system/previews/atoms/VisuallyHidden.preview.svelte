<script lang="ts">
import Text from "#shared/ui/atoms/Text.svelte";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="Read, but not shown">
  <Text>
    <span aria-hidden="true">2/5</span>
    <VisuallyHidden>2 of 5 tasks done</VisuallyHidden>
  </Text>
</Specimen>
