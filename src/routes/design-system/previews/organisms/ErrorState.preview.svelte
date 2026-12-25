<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab, then Enter or Space", action: "Tries again" },
];
</script>

<script lang="ts">
  import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
  import Specimen from "../../Specimen.svelte";

  let attempts = $state(1);
</script>

<Specimen title="With a way to try again" stacked>
  <ErrorState
    title="Could not load the note"
    detail="The database is locked. Tried {attempts} times."
    onRetry={() => attempts++}
  />
</Specimen>

<Specimen title="Without it" stacked>
  <ErrorState title="Could not load the chantiers" />
</Specimen>
