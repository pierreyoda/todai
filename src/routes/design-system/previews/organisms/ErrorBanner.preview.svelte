<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Goes to its actions" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
  import Specimen from "../../Specimen.svelte";

  let shown = $state(true);
</script>

<Specimen title="Errors" stacked>
  {#if shown}
    <ErrorBanner
      title="Could not save the note"
      error="/home/harbor/data/todai.sqlite: the database is locked"
      hint="It's saved again at the next change."
      action={{ label: "Try again", onClick: () => {} }}
      onDismiss={() => (shown = false)}
    />
  {:else}
    <Button variant="secondary" size="sm" onclick={() => (shown = true)}>
      Fail again
    </Button>
  {/if}
  <ErrorBanner title="Could not list the backups" error={new Error("Offline")} />
  <ErrorBanner title="Could not connect" error={undefined} />
</Specimen>
