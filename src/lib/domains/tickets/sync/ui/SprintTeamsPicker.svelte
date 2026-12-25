<script lang="ts">
import Badge from "#shared/ui/atoms/Badge.svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { countTickets } from "../model/messages";
import {
  countOfTeam,
  countPicked,
  isEverythingPicked,
  isNothingPicked,
  PICK_NOTHING,
  pickEverything,
  type TeamPick,
  togglePick,
} from "../model/teams";
import type { SprintTeamChoices } from "../model/types";

/** Picks the teams whose tickets a sprint has. */
type SprintTeamsPickerProps = {
  choices: SprintTeamChoices;
  pick: TeamPick;
  onPick: (pick: TeamPick) => void;
  /** To read the teams of another column of the tickets. */
  onColumn: (columnId: string) => void;
  /** Whether todai can tell the tickets of the user. */
  knowsMine: boolean;
};
const { choices, pick, onPick, onColumn, knowsMine }: SprintTeamsPickerProps =
  $props();

const uid = $props.id();
let isChangingColumn = $state(false);
const isAll = $derived(isEverythingPicked(choices, pick));
/** `null` is for the tickets without a team. */
const rows = $derived([
  ...choices.teams.map((team) => ({
    ...team,
    isPicked: pick.teamIds.has(team.id),
  })),
  { id: null, name: "No team", isMine: false, isPicked: pick.withoutTeam },
]);
const total = $derived(countPicked(choices.groups, pick));
</script>

<Stack gap="sm">
  <Inline gap="md" justify="between" class="mr-3 ml-[13px]">
    <FieldCheckbox
      label="All the teams"
      checked={isAll}
      indeterminate={!isAll && !isNothingPicked(pick)}
      onchange={() => onPick(isAll ? PICK_NOTHING : pickEverything(choices))}
    />
    <Text as="span" size="small" level="muted" tabular role="status">
      {total.picked} of {countTickets(total.all)}
    </Text>
  </Inline>
  <!-- Scrolls alone, with the total always in view -->
  <Card padding="none">
    <ScrollArea contained class="max-h-[clamp(8rem,100dvh-26rem,28rem)]">
      <List items={rows} label="Teams" divided>
        {#snippet item(team)}
          {@const id = `${uid}-${team.id}`}
          {#snippet leading()}
            <Checkbox
              {id}
              checked={team.isPicked}
              onchange={() => onPick(togglePick(pick, team.id))}
            />
          {/snippet}
          {#snippet title()}
            <Text
              as="span"
              size="control"
              level={team.id === null || !team.name ? "muted" : "strong"}
            >
              {team.name || "Untitled"}
            </Text>
          {/snippet}
          {#snippet mine()}<Badge size="sm">Your team</Badge>{/snippet}
          <ListItem
            for={id}
            {title}
            {leading}
            marks={team.isMine ? mine : undefined}
            trailing={String(countOfTeam(choices.groups, team.id))}
          />
        {/snippet}
      </List>
    </ScrollArea>
  </Card>
</Stack>
{#if knowsMine}
  <Text size="small" level="muted">
    Your own tickets always come, whatever their team.
  </Text>
{/if}
{#if choices.column && choices.columns.length > 1}
  {#if isChangingColumn}
    <FieldSelect
      label="Column with the teams"
      options={choices.columns.map(({ id, name }) => ({
        value: id,
        label: name,
      }))}
      bind:value={() => choices.column?.id ?? null, (id) => id && onColumn(id)}
    />
  {:else}
    <Inline gap="xs">
      <Text as="span" size="small" level="muted">
        From the column “{choices.column.name}”.
      </Text>
      <Button variant="ghost" size="xs" onclick={() => (isChangingColumn = true)}>
        Use another one
      </Button>
    </Inline>
  {/if}
{/if}
