<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import { dateToTodaiDate, formatWeek } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconArrowTopRightOnSquare from "#shared/ui/icons/IconArrowTopRightOnSquare.svelte";
import PageHeader from "#shared/ui/wrappers/PageHeader.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import { sprintsRefreshQueryOptions } from "../api/queries";
import { sprintState } from "../model/sprints";
import type { Sprint } from "../model/types";
import type { LitShares } from "../model/weights";
import PlanningProgress from "./PlanningProgress.svelte";
import SprintBadge from "./SprintBadge.svelte";
import SprintNotices from "./SprintNotices.svelte";
import SprintUpsertModal from "./SprintUpsertModal.svelte";

type SprintHeaderProps = {
  sprint: Sprint;
  /** Opens its page in Notion. */
  onOpen: (url: string) => void;
  /** After its own buttons, e.g. how to show its tickets. */
  actions?: Snippet;
  /** What stays bright of its progress, if only some of its tickets are shown. */
  lit?: LitShares;
  /** After its progress, e.g. the one of some of its tickets. */
  progress?: Snippet;
};
const {
  sprint,
  onOpen,
  actions: pageActions,
  lit,
  progress,
}: SprintHeaderProps = $props();

// Kept up to date while it's shown
createQuery(() => ({
  ...sprintsRefreshQueryOptions,
  enabled: !!sprint.notion,
}));

let editing = $state(false);
const onDeleted = () => goto(resolve("/(workspace)/sprints"));
</script>

<PageHeader title={sprint.name} divided>
  {#snippet meta()}
    <SprintBadge state={sprintState(sprint, dateToTodaiDate(new Date()))} />
  {/snippet}
  {#snippet actions()}
    {#if sprint.notion}
      {@const { url } = sprint.notion}
      <Button
        variant="secondary"
        size="sm"
        icon={IconArrowTopRightOnSquare}
        onclick={() => onOpen(url)}
      >
        Open in Notion
      </Button>
    {/if}
    <Button variant="secondary" size="sm" onclick={() => (editing = true)}>
      Edit
    </Button>
    {@render pageActions?.()}
  {/snippet}
  {#snippet details()}
    <Text as="span" tabular>
      {formatWeek({ start: sprint.startDay, end: sprint.endDay })}
    </Text>
    <PlanningProgress progress={sprint} {lit} isLarge />
    {@render progress?.()}
  {/snippet}
  <SprintNotices {sprint} {onDeleted} />
  {#if sprint.goal}
    <ScrollArea label="Goal" class="max-h-20 max-w-prose">
      <Text level="muted" preserve>{sprint.goal}</Text>
    </ScrollArea>
  {/if}
</PageHeader>
{#if editing}
  <SprintUpsertModal
    bind:show={editing}
    existing={sprint}
    {onDeleted}
  />
{/if}
