<script lang="ts">
import type { Sprint } from "#domains/planning";
import Avatar from "#shared/ui/atoms/Avatar.svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import Skeleton from "#shared/ui/atoms/Skeleton.svelte";
import EmptyState from "#shared/ui/organisms/EmptyState.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import type { RecapGap } from "../model/gaps";

/** Why Team Recap has nothing to show, and what to do about it. */
type RecapGapStateProps = {
  gap: RecapGap;
  sprint: Sprint | undefined;
  /** The title of the database of the tickets in Notion. */
  database: string;
  /** To sync the tickets of the sprint. */
  onSync: () => void;
};
const { gap, sprint, database, onSync }: RecapGapStateProps = $props();

const openSprints = () => goto(resolve("/(workspace)/sprints"));
const state = $derived.by(() => {
  switch (gap) {
    case "people":
      return {
        title: "Who is in your team?",
        text: "Choose people from Notion, and see here who works on which chantier, sprint after sprint.",
        label: "Choose people",
        act: () => goto(`${resolve("/settings/team")}#recap-people`),
      };
    case "syncedTickets":
      return {
        title: "No tickets from Notion yet",
        text: "The people come from the tickets in Notion. Sync a sprint first.",
        label: "Open the sprints",
        act: openSprints,
      };
    case "sprint":
      return {
        title: "There is no sprint yet",
        text: "Team Recap shows the tickets of one sprint at a time.",
        label: "Open the sprints",
        act: openSprints,
      };
    case "sprintSync":
      return {
        title: `The tickets of ${sprint?.name} aren't synced yet`,
        text: "Sync them from Notion to see who has each one.",
        label: "Sync its tickets",
        act: onSync,
      };
    case "connection":
      return {
        title: "Who has each ticket?",
        text: "Connect this workspace to Notion to see who has each ticket.",
        label: "Connect Notion",
        act: () => goto(resolve("/settings/integrations")),
      };
    case "peopleColumn":
      return {
        title: "Who has each ticket?",
        text: `Your ${database || "tickets"} database has no column that tells who has each ticket.`,
      };
  }
});
</script>

{#snippet action()}
  <Button onclick={state.act}>{state.label}</Button>
{/snippet}

<EmptyState
  title={state.title}
  hint={state.text}
  actions={state.act ? action : undefined}
>
  <!-- Columns to be -->
  {#snippet illustration()}
    <Inline gap="md">
      {#each [2, 1, 3] as cards (cards)}
        <Card variant="dashed" padding="sm" gap="sm" class="h-28 w-20">
          <Avatar name={null} />
          {#each { length: cards }}
            <Skeleton shape="block" still class="h-4" />
          {/each}
        </Card>
      {/each}
    </Inline>
  {/snippet}
</EmptyState>
