<script lang="ts">
import { formatWeek } from "#core/time";
import type { Sprint } from "#domains/planning";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ActionBar from "#shared/ui/organisms/ActionBar.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import type { NotionOption } from "../../links/model/types";
import { MAX_CHANGES, type SprintChoice } from "../model/changes";
import type { BulkEdit } from "../model/types";
import ChoiceRow from "./ChoiceRow.svelte";

/** Floats over the bottom of a list while some of its tickets are selected: picks what to change them to. */
type BulkEditBarProps = {
  /** How many tickets are selected. */
  count: number;
  edit: BulkEdit;
  /** Those that the tickets can be put in, in a row of their own: none if it's empty. */
  sprints: readonly SprintChoice[];
  /** The room that it has, in pixels. */
  width: number;
  /** Why the changes couldn't be shown, if so. */
  problem: string | null;
  /** Without what stays. A `null` sprint is for none. */
  onReview: (picked: { option?: NotionOption; sprint?: Sprint | null }) => void;
  /** Picks the options, without any yet. */
  onConfigure: () => void;
  /** `hadFocus` tells whether the bar goes away with the focus. */
  onClear: (hadFocus: boolean) => void;
};
const {
  count,
  edit,
  sprints,
  width,
  problem,
  onReview,
  onConfigure,
  onClear,
}: BulkEditBarProps = $props();

const NO_SPRINT = "none";

let optionId = $state<NotionOption["id"] | null>(null);
let sprintKey = $state<Sprint["id"] | typeof NO_SPRINT | null>(null);
/** Not one that the settings don't have anymore. */
const option = $derived(edit.options.find(({ id }) => id === optionId));
const hasSprints = $derived(sprints.length > 0);
/** `undefined` to keep theirs. */
const sprint = $derived(
  hasSprints && sprintKey === NO_SPRINT
    ? null
    : sprints.find(({ sprint }) => sprint.id === sprintKey)?.sprint,
);
const isTooMany = $derived(count > MAX_CHANGES);
const canReview = $derived(option !== undefined || sprint !== undefined);
/** What's left by the other parts of the bar: next to its only row, or on the side of both. */
const room = $derived(width - (hasSprints ? 250 : 340) - (isTooMany ? 90 : 0));

const sprintItems = $derived([
  ...sprints.map(({ sprint: { id, name, startDay, endDay }, mark }) => ({
    key: id,
    name,
    mark,
    detail: formatWeek({ start: startDay, end: endDay }),
  })),
  { key: NO_SPRINT, name: "None" } as const,
]);
</script>

{#snippet limit()}
  <Text as="span" size="control" tone="warning" role="alert">
    {MAX_CHANGES} at most
  </Text>
{/snippet}

{#snippet review()}
  <Button
    size="sm"
    class="flex-1"
    disabled={!canReview || isTooMany}
    onclick={() => onReview({ option, sprint })}
  >
    Review…
  </Button>
{/snippet}

<ActionBar
  label="With the selected tickets"
  {count}
  detail={isTooMany ? limit : undefined}
  stacked={hasSprints}
  actions={edit.options.length > 0 || hasSprints ? review : undefined}
  {onClear}
>
  <Stack gap="sm">
    {#if edit.options.length === 0}
      <Button
        variant="secondary"
        size="sm"
        class="self-start"
        onclick={onConfigure}
      >
        Choose the statuses…
      </Button>
    {:else}
      <ChoiceRow
        label={edit.column.name}
        items={edit.options.map(({ id, ...it }) => ({ key: id, ...it }))}
        bind:picked={optionId}
        {room}
        aligned={hasSprints}
      />
    {/if}
    {#if hasSprints}
      <ChoiceRow
        label="Sprint"
        items={sprintItems}
        bind:picked={sprintKey}
        {room}
        aligned
      />
    {/if}
    {#if problem}
      <Text as="span" size="control" tone="warning" role="alert">{problem}</Text>
    {/if}
  </Stack>
</ActionBar>
