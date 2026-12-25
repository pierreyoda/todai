<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Goes to its actions" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
  import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
  import Specimen from "../../Specimen.svelte";

  const TONES = ["info", "success", "warning", "danger"] as const;
  let count = $state(0);
</script>

<Specimen title="Tones" stacked>
  {#each TONES as tone (tone)}
    <InlineMessage {tone} title="A message of tone {tone}">
      What it means, and what to do about it.
    </InlineMessage>
  {/each}
</Specimen>

<Specimen title="Actions" stacked>
  <InlineMessage
    tone="warning"
    title="A column is missing"
    action={{ label: "Choose it", onClick: () => count++ }}
  />
  <InlineMessage tone="warning" title="Your pull request was closed">
    Push your changes again, or give them up.
    {#snippet action()}
      <Button variant="secondary" size="xs">Push again</Button>
      <ConfirmButton variant="ghost" size="xs">Give them up</ConfirmButton>
    {/snippet}
  </InlineMessage>
  <Text data-count>Chosen {count} times</Text>
</Specimen>

<Specimen title="Plain" stacked>
  {#each TONES as tone (tone)}
    <InlineMessage {tone} variant="plain">Only words, of tone {tone}</InlineMessage>
  {/each}
  <InlineMessage tone="danger" variant="plain" title="Could not move them">
    The database is locked
  </InlineMessage>
</Specimen>
