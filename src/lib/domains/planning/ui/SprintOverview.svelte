<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import { dateToTodaiDate, formatWeek } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconArrowDownTray from "#shared/ui/icons/IconArrowDownTray.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { resolve } from "$app/paths";
import { notionDatabaseQueryOptions } from "../api/queries";
import { isUnused, sprintsByState } from "../model/sprints";
import type { Sprint } from "../model/types";
import ItemProgress from "./ItemProgress.svelte";
import PlanningOverview from "./PlanningOverview.svelte";
import SprintsNotionLine from "./SprintsNotionLine.svelte";
import SprintUpsertModal from "./SprintUpsertModal.svelte";
import UnavailablePage from "./UnavailablePage.svelte";

type SprintOverviewProps = {
  sprints: readonly Sprint[];
  /** Whether the workspace is connected to Notion. */
  isConnected: boolean;
  /** To get the sprints from Notion, or to change their database. */
  onSetup: () => void;
  /** Above them, e.g. what's left of the last one. */
  children?: Snippet;
};
const { sprints, isConnected, onSetup, children }: SprintOverviewProps =
  $props();

const notion = createQuery(() => notionDatabaseQueryOptions);
const setup = $derived(notion.data?.sprints);

const byState = $derived(sprintsByState(sprints, dateToTodaiDate(new Date())));
const sections = $derived([
  { title: "Current", items: byState.current },
  { title: "Upcoming", items: byState.upcoming },
  {
    title: "Ended",
    items: byState.ended.filter((sprint) => !isUnused(sprint)),
  },
]);

let creating = $state(false);
</script>

{#snippet unavailable()}
  <UnavailablePage />
{/snippet}

<PlanningOverview
  title="Sprints"
  subtitle="Periods to plan tickets in, whether or not they have a day."
  createLabel="New sprint"
  onCreate={() => (creating = true)}
  {sections}
  empty={{
    title: "No sprints yet",
    hint: "Create one, then add tickets to it from its page or from their menu.",
    icon: IconFlag,
  }}
>
  {#snippet actions()}
    {#if notion.isSuccess && !setup}
      <Button variant="secondary" icon={IconArrowDownTray} onclick={onSetup}>
        Get sprints from Notion
      </Button>
    {/if}
  {/snippet}
  {#snippet item(sprint)}
    <ListItem
      variant="card"
      size="lg"
      href={resolve("/(workspace)/sprints/[id]", { id: sprint.id })}
      title={sprint.name}
      detail={sprint.notion && !sprint.notion.isAvailable
        ? unavailable
        : (sprint.goal ?? undefined)}
    >
      {#snippet trailing()}
        <Inline gap="lg">
          <Text as="span" tabular>
            {formatWeek({ start: sprint.startDay, end: sprint.endDay })}
          </Text>
          <ItemProgress progress={sprint} />
        </Inline>
      {/snippet}
    </ListItem>
  {/snippet}
  {#if setup}
    <SprintsNotionLine {setup} {isConnected} {onSetup} />
  {/if}
  {@render children?.()}
</PlanningOverview>
{#if creating}
  <SprintUpsertModal bind:show={creating} />
{/if}
