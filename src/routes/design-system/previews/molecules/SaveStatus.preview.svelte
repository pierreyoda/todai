<script lang="ts">
import SaveStatus from "#shared/ui/molecules/SaveStatus.svelte";
import Specimen from "../../Specimen.svelte";

const SAVED_AT = new Date(2026, 5, 12, 14, 32);
</script>

<Specimen title="States">
  <SaveStatus status="idle" />
  <SaveStatus status="pending" />
  <SaveStatus status="saving" savedAt={SAVED_AT} />
  <SaveStatus status="idle" savedAt={SAVED_AT} />
  <SaveStatus status="error" savedAt={SAVED_AT} />
</Specimen>
