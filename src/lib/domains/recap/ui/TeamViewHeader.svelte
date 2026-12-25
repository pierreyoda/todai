<script lang="ts">
import type { Snippet } from "svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import Tabs from "#shared/ui/organisms/Tabs.svelte";
import PageHeader from "#shared/ui/wrappers/PageHeader.svelte";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import { plural } from "../model/words";
import { recapView } from "../state/recapView.svelte";
import { TEAM_TABS, TEAM_TABS_ID } from "./teamTabs";

/** The title of Team View, on one line with its tabs: what they show gets all the height left. */
type TeamViewHeaderProps = {
  /** How many people are in the team. */
  people: number;
  /** About the sprint. */
  children?: Snippet;
};
const { people, children }: TeamViewHeaderProps = $props();
</script>

<PageHeader title="Team View">
  {#snippet meta()}
    <Tabs
      id={TEAM_TABS_ID}
      label="Views of the team"
      tabs={TEAM_TABS}
      size="md"
      bind:value={recapView.tab}
    />
  {/snippet}
  {#snippet actions()}
    {@render children?.()}
    <Button
      variant="secondary"
      icon={IconUsers}
      title="Choose who is in the team"
      onclick={() => goto(`${resolve("/settings/team")}#people`)}
    >
      {plural(people, "person", "people")}
    </Button>
  {/snippet}
</PageHeader>
