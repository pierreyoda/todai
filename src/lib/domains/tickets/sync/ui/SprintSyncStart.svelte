<script lang="ts">
import type { UUID } from "node:crypto";
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ButtonGroup from "#shared/ui/molecules/ButtonGroup.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { sprintTeamsQueryOptions } from "../api/queries";
import { countTickets } from "../model/messages";
import {
  isNothingPicked,
  suggestedPick,
  type TeamPick,
  toSprintTeams,
} from "../model/teams";
import type { NotionTickets, SprintTeams } from "../model/types";
import SprintTeamsPicker from "./SprintTeamsPicker.svelte";
import TicketSyncStart from "./TicketSyncStart.svelte";

/** Lets the user pick the teams whose tickets a sprint has, then confirm that these tickets are synced. */
type SprintSyncStartProps = {
  id: UUID;
  name: string;
  setup: NotionTickets;
  /** Whether its tickets are already synced: other teams are picked then. */
  isSynced: boolean;
  /** Bindable: whether the teams are being picked, rather than their tickets confirmed. */
  isPicking: boolean;
  /** To change the database of the tickets, or its columns. */
  onChange: () => void;
  onDone: () => void;
  onCancel: () => void;
};
let {
  id,
  name,
  setup,
  isSynced,
  isPicking = $bindable(),
  onChange,
  onDone,
  onCancel,
}: SprintSyncStartProps = $props();

/** How many tickets were read so far. */
let read = $state(0);
/** The column that the user picked for the teams, if any. */
let columnId = $state<string | null>(null);
const choices = createQuery(() =>
  sprintTeamsQueryOptions(id, setup, columnId, (count) => (read = count)),
);
/** As changed here: `null` until then, to follow what's suggested. */
let edited = $state.raw<TeamPick | null>(null);
const pick = $derived(
  edited ?? (choices.data ? suggestedPick(choices.data) : null),
);
/** What was picked: `null` for all the tickets. */
let teams = $state.raw<SprintTeams | null>(null);

const readColumn = (picked: string | null) => {
  if (!picked || picked === choices.data?.column?.id) return;
  columnId = picked;
  edited = null;
};

const confirm = (picked: SprintTeams | null) => {
  teams = picked;
  isPicking = false;
};
</script>

{#if !isPicking}
  <TicketSyncStart
    scope={{ kind: "sprint", id }}
    {name}
    {setup}
    {teams}
    {isSynced}
    {onChange}
    onBack={() => (isPicking = true)}
    {onDone}
    {onCancel}
  />
{:else}
  <Stack gap="lg">
    {#if choices.isFetching || choices.isPending}
      <LoadingState
        size="sm"
        label={read > 0
          ? `${countTickets(read)} read from Notion…`
          : "Reading the teams from Notion…"}
        class="min-h-48 justify-center"
      />
    {:else if choices.isError}
      <ErrorBanner
        title="Could not read the teams from Notion"
        error={choices.error}
        action={{ label: "Try again", onClick: () => void choices.refetch() }}
      />
    {:else if choices.data?.column && pick}
      <Text level="muted">
        Which teams have their tickets in todai? Your teammates get the same ones
        for this sprint, once you push.
      </Text>
      <SprintTeamsPicker
        choices={choices.data}
        {pick}
        onPick={(changed) => (edited = changed)}
        onColumn={readColumn}
        knowsMine={!!setup.peopleColumn}
      />
    {:else if choices.data}
      <Text level="muted">
        todai can't read the teams of the tickets. In Notion, give its
        integration access to the database of the teams, then try again.
      </Text>
      {#if choices.data.columns.length > 0}
        <FieldSelect
          label="Column with the teams"
          options={[
            { value: null, label: "Pick a column…" },
            ...choices.data.columns.map((column) => ({
              value: column.id,
              label: column.name,
            })),
          ]}
          bind:value={() => columnId, readColumn}
        />
      {/if}
    {/if}
  </Stack>
  <ButtonGroup align="end" class="mt-1">
    <Button variant="ghost" onclick={onCancel}>Cancel</Button>
    {#if choices.data && !choices.data.column && !choices.isFetching}
      <Button variant="secondary" onclick={() => confirm(null)}>
        Sync all the teams
      </Button>
      <Button onclick={() => choices.refetch()}>Try again</Button>
    {:else}
      <Button
        disabled={!pick || choices.isFetching || isNothingPicked(pick)}
        onclick={() =>
          choices.data && pick && confirm(toSprintTeams(choices.data, pick))}
      >
        Continue
      </Button>
    {/if}
  </ButtonGroup>
{/if}
