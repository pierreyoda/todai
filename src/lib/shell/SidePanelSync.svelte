<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { onMount } from "svelte";
import {
  followLocalChanges,
  openOnGitHub,
  SyncWindows,
  syncStatusQueryOptions,
  syncWindows,
} from "#domains/team";
import IconArrowDownTray from "#shared/ui/icons/IconArrowDownTray.svelte";
import IconArrowUpTray from "#shared/ui/icons/IconArrowUpTray.svelte";
import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
import IconPullRequest from "#shared/ui/icons/IconPullRequest.svelte";
import NavItem from "#shared/ui/molecules/NavItem.svelte";
import SidebarSection from "#shared/ui/organisms/SidebarSection.svelte";
import { formatDateTime } from "#shared/utils/timestamps.ts";

/** Pulls and pushes the active workspace, which has a team, and tells where this stands. */

const status = createQuery(() => syncStatusQueryOptions);
onMount(followLocalChanges);

const proposal = $derived(status.data?.proposal);
const count = (value: number | undefined) =>
  value ? value.toLocaleString("en-US") : undefined;
</script>

<SidebarSection label="Team synchronization" divided>
  <NavItem
    icon={IconArrowDownTray}
    label="Pull"
    hint={status.data?.lastPulledAt
      ? formatDateTime(status.data.lastPulledAt)
      : undefined}
    onclick={() => syncWindows.open("pull")}
  />
  <NavItem
    icon={IconArrowUpTray}
    label="Push"
    hint={count(status.data?.toPush)}
    onclick={() => syncWindows.open("push")}
  />
  {#if proposal?.state === "open"}
    <NavItem
      icon={IconPullRequest}
      label="In review"
      hint={count(status.data?.inReview)}
      indicator={proposal.isOutdated
        ? "Out of date: push again to update your pull request"
        : undefined}
      indicatorTone="warning"
      onclick={() => openOnGitHub(proposal.url)}
    />
  {/if}
  {#if status.data && status.data.conflicts > 0}
    <NavItem
      icon={IconExclamationTriangle}
      label="Conflicts"
      hint={count(status.data.conflicts)}
      indicator="To resolve before pushing"
      indicatorTone="warning"
      onclick={() => syncWindows.open("conflicts")}
    />
  {/if}
</SidebarSection>
<SyncWindows />
