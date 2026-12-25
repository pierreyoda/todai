<script lang="ts">
import type { ClassValue } from "svelte/elements";
import Icon from "#shared/ui/atoms/Icon.svelte";
import IconDocument from "#shared/ui/icons/IconDocument.svelte";
import IconIssue from "#shared/ui/icons/IconIssue.svelte";
import IconIssueCompleted from "#shared/ui/icons/IconIssueCompleted.svelte";
import IconIssueNotPlanned from "#shared/ui/icons/IconIssueNotPlanned.svelte";
import IconLink from "#shared/ui/icons/IconLink.svelte";
import IconPullRequest from "#shared/ui/icons/IconPullRequest.svelte";
import IconPullRequestClosed from "#shared/ui/icons/IconPullRequestClosed.svelte";
import IconPullRequestDraft from "#shared/ui/icons/IconPullRequestDraft.svelte";
import IconPullRequestMerged from "#shared/ui/icons/IconPullRequestMerged.svelte";
import IconTableCells from "#shared/ui/icons/IconTableCells.svelte";
import type { IconComponent } from "#shared/ui/props.ts";
import { stateHue } from "../model/colors";
import type { ItemState, TicketLinkKind } from "../model/types";

type LinkKindIconProps = {
  kind: TicketLinkKind;
  /** Where its pull request or issue stands, once known: picks the icon's variant, and colors it as GitHub does. */
  state?: ItemState;
  /** A Notion link's, once known: a whole database rather than a page. */
  variant?: "database";
  /** For its placement only. */
  class?: ClassValue;
};
const { kind, state, variant, class: extraClass }: LinkKindIconProps = $props();

const PULL_ICONS: Partial<Record<ItemState, IconComponent>> = {
  draft: IconPullRequestDraft,
  merged: IconPullRequestMerged,
  closed: IconPullRequestClosed,
};
const ISSUE_ICONS: Partial<Record<ItemState, IconComponent>> = {
  completed: IconIssueCompleted,
  not_planned: IconIssueNotPlanned,
  duplicate: IconIssueNotPlanned,
  closed: IconIssueNotPlanned,
};

const icon = $derived.by((): IconComponent => {
  switch (kind) {
    case "github_pull":
      return (state && PULL_ICONS[state]) ?? IconPullRequest;
    case "github_issue":
      return (state && ISSUE_ICONS[state]) ?? IconIssue;
    case "notion":
      return variant === "database" ? IconTableCells : IconDocument;
    case "url":
      return IconLink;
  }
});
</script>

<Icon {icon} hue={state && stateHue(state)} class={extraClass} />
