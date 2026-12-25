<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import { activeWorkspaceQueryOptions } from "#domains/workspaces";
import Text from "#shared/ui/atoms/Text.svelte";
import TagLabel from "#shared/ui/molecules/TagLabel.svelte";
import type { PopoverTriggerAttributes } from "#shared/ui/organisms/Popover.svelte";
import type { Ticket } from "../../model/types";
import { itemState } from "../model/github";
import type { TicketLink } from "../model/types";
import GitHubIssueDetails from "./GitHubIssueDetails.svelte";
import GitHubPullDetails from "./GitHubPullDetails.svelte";
import LinkPopover from "./LinkPopover.svelte";

/** A GitHub pull request's or issue's details, as linked to a ticket. */
type GitHubLinkPopoverProps = {
  /** A GitHub link of `ticket`. */
  link: TicketLink;
  ticket: Ticket;
  /** What opens it: its chip. */
  trigger: Snippet<[PopoverTriggerAttributes]>;
};
const { link, ticket, trigger }: GitHubLinkPopoverProps = $props();

const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);

const snapshot = $derived(
  link.snapshot?.type === "pull_request" || link.snapshot?.type === "issue"
    ? link.snapshot
    : undefined,
);
const github = $derived(link.github);
const isIssue = $derived(
  snapshot ? snapshot.type === "issue" : link.kind === "github_issue",
);
</script>

{#snippet where()}
  {isIssue ? "Issue" : "Pull request"}
  {#if github}
    · {github.owner}/{github.repo} #{github.number}
  {/if}
{/snippet}

{#snippet extras()}
  {#if snapshot?.type === "pull_request"}
    {@const branches = `${snapshot.headRef} → ${snapshot.baseRef}`}
    <Text as="span" size="small" level="muted" truncate title={branches}>
      {branches}
    </Text>
  {:else if snapshot}
    {#each snapshot.labels as label (label.name)}
      <TagLabel name={label.name} color={label.color} />
    {/each}
  {/if}
{/snippet}

{#snippet fetchErrorNotice(fetchError: NonNullable<TicketLink["fetchError"]>)}
  {#if fetchError === "sso_required"}
    Its organization requires single sign-on: authorize the GitHub CLI's
    token for it on github.com, then refresh.
  {:else}
    GitHub doesn't let {activeWorkspace.data?.githubLogin ?? "this account"}
    see it: it may be private, deleted, or not approved by its organization.
  {/if}
{/snippet}

{#snippet details()}
  {#if snapshot?.type === "pull_request"}
    <GitHubPullDetails {snapshot} {ticket} />
  {:else if snapshot?.type === "issue"}
    <GitHubIssueDetails {snapshot} {ticket} />
  {/if}
{/snippet}

<LinkPopover
  {link}
  provider="github"
  {trigger}
  iconState={snapshot && itemState(snapshot)}
  {where}
  {extras}
  {fetchErrorNotice}
  details={snapshot ? details : undefined}
/>
