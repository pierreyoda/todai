<script lang="ts">
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="A screen" stacked>
  <LoadingState label="Loading the chantiers…" />
</Specimen>

<Specimen title="A part of a screen">
  <LoadingState size="sm" />
  <LoadingState size="sm" label="Reading the pages…" />
</Specimen>
