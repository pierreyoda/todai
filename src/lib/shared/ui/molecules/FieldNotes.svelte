<script lang="ts">
import Text from "../atoms/Text.svelte";
import type { Content } from "../props";

/** The hint and the error of a field or of a group of fields: a part of `Field` and `FieldSet`. */
type FieldNotesProps = {
  /** For the `aria-describedby` of what they're about. */
  id: string;
  hint?: Content;
  error?: Content | null;
};
const { id, hint, error }: FieldNotesProps = $props();
</script>

{#snippet content(value: Content)}
  {#if typeof value === "string"}{value}{:else}{@render value()}{/if}
{/snippet}

{#if hint || error}
  <div {id} class="notes">
    {#if error}
      <Text size="body" tone="danger" role="alert">{@render content(error)}</Text>
    {/if}
    {#if hint}
      <Text size="small" level="muted">{@render content(hint)}</Text>
    {/if}
  </div>
{/if}

<style lang="postcss">
  @reference "../theme.css";

  .notes {
    @apply flex flex-col gap-1;
  }
</style>
