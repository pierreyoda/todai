<script lang="ts">
import { NotionColorDot } from "#core/integrations";
import Text from "#shared/ui/atoms/Text.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import type { NotionOption } from "../../links/model/types";

/** An option of a column in Notion, with its color: `null` for none. */
type OptionPillProps = {
  option: NotionOption | null;
  size?: "small" | "body";
};
const { option, size = "small" }: OptionPillProps = $props();
</script>

{#if option}
  <Inline as="span" gap="xs">
    <NotionColorDot color={option.color} />
    <Text as="span" {size} truncate title={option.name}>{option.name}</Text>
  </Inline>
{:else}
  <Text as="em" {size} level="muted">Empty</Text>
{/if}
