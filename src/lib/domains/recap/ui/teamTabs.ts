import type { Tab } from "#shared/ui/organisms/Tabs.svelte";
import type { TeamTab } from "../model/types";

export const TEAM_TABS: readonly Tab<TeamTab>[] = [
  { value: "recap", label: "Recap" },
  { value: "constellation", label: "Constellation" },
];

/** Connects the tabs to their contents. */
export const TEAM_TABS_ID = "team-view";
