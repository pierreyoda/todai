<script lang="ts">
import type { Snippet } from "svelte";
import { tabId, tabPanelId } from "#shared/ui/organisms/tabIds.ts";
import type { TeamTab } from "../model/types";
import { TEAM_TABS_ID } from "./teamTabs";

/** The content of a tab of Team View, as high as the page. */
type TeamViewPanelProps = {
  tab: TeamTab;
  children: Snippet;
};
const { tab, children }: TeamViewPanelProps = $props();
</script>

<div
  id={tabPanelId(TEAM_TABS_ID, tab)}
  role="tabpanel"
  aria-labelledby={tabId(TEAM_TABS_ID, tab)}
  class="flex min-h-0 min-w-0 flex-1 flex-col gap-4"
>
  {@render children()}
</div>
