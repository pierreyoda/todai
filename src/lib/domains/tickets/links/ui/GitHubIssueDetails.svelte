<script lang="ts">
import DescriptionList from "#shared/ui/molecules/DescriptionList.svelte";
import { formatRelativeTime } from "#shared/utils/timestamps.ts";
import type { Ticket } from "../../model/types";
import type { IssueSnapshot } from "../model/types";
import GitHubRelatedItems from "./GitHubRelatedItems.svelte";

/** An issue's details, in its link's popover. */
type GitHubIssueDetailsProps = {
  snapshot: IssueSnapshot;
  /** The ticket linked to it. */
  ticket: Ticket;
};
const { snapshot, ticket }: GitHubIssueDetailsProps = $props();
</script>

{#snippet closedBy()}
  <GitHubRelatedItems items={snapshot.closedBy} {ticket} />
{/snippet}

<DescriptionList
  divided
  labelWidth="sm"
  items={[
    ...(snapshot.closedBy.length > 0
      ? [{ label: "Closed by", value: closedBy }]
      : []),
    {
      label: snapshot.assignees.length > 1 ? "Assignees" : "Assignee",
      value: snapshot.assignees.join(", ") || "Nobody",
    },
    ...(snapshot.milestone
      ? [{ label: "Milestone", value: snapshot.milestone }]
      : []),
    {
      label: "Updated",
      value: [
        formatRelativeTime(snapshot.updatedAt),
        snapshot.author && `opened by ${snapshot.author}`,
        `${snapshot.comments} ${snapshot.comments === 1 ? "comment" : "comments"}`,
      ]
        .filter(Boolean)
        .join(" · "),
    },
  ]}
/>
