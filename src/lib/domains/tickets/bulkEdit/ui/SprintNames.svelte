<script lang="ts">
import Icon from "#shared/ui/atoms/Icon.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { nameSprints, type SprintName } from "../model/changes";

/** The sprints that a ticket is in. */
type SprintNamesProps = {
  sprints: readonly SprintName[];
  /** All those of the workspace: only what tells them apart is shown. */
  all: readonly SprintName[];
};
const { sprints, all }: SprintNamesProps = $props();

const names = $derived(nameSprints(sprints, all));
</script>

{#if names}
  <Inline
    as="span"
    gap="xs"
    title={sprints.map(({ name }) => name).join(" + ")}
  >
    <Icon icon={IconFlag} size="xs" tone="neutral" />
    <Text as="span" size="small" tabular>{names}</Text>
  </Inline>
{:else}
  <Text as="em" size="small" level="muted">None</Text>
{/if}
