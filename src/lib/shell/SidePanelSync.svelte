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
import { formatDateTime } from "#shared/utils/timestamps.ts";
import SidePanelRow from "./SidePanelRow.svelte";

/** Pulls and pushes the active workspace, which has a team, and tells where this stands. */

const status = createQuery(() => syncStatusQueryOptions);
onMount(followLocalChanges);

const proposal = $derived(status.data?.proposal);
const count = (value: number | undefined) =>
  value ? value.toLocaleString("en-US") : undefined;
</script>

<section class="sync" aria-label="Team synchronization">
  <SidePanelRow
    label="Pull"
    hint={status.data?.lastPulledAt
      ? formatDateTime(status.data.lastPulledAt)
      : undefined}
    onclick={() => syncWindows.open("pull")}
  >
    {#snippet icon()}
      <IconArrowDownTray />
    {/snippet}
  </SidePanelRow>
  <SidePanelRow
    label="Push"
    hint={count(status.data?.toPush)}
    onclick={() => syncWindows.open("push")}
  >
    {#snippet icon()}
      <IconArrowUpTray />
    {/snippet}
  </SidePanelRow>
  {#if proposal?.state === "open"}
    <SidePanelRow
      label="In review"
      hint={count(status.data?.inReview)}
      indicator={proposal.isOutdated
        ? "Out of date: push again to update your pull request"
        : undefined}
      indicatorTone="warning"
      onclick={() => openOnGitHub(proposal.url)}
    >
      {#snippet icon()}
        <IconPullRequest />
      {/snippet}
    </SidePanelRow>
  {/if}
  {#if status.data && status.data.conflicts > 0}
    <SidePanelRow
      label="Conflicts"
      hint={count(status.data.conflicts)}
      indicator="To resolve before pushing"
      indicatorTone="warning"
      onclick={() => syncWindows.open("conflicts")}
    >
      {#snippet icon()}
        <IconExclamationTriangle class="size-4" />
      {/snippet}
    </SidePanelRow>
  {/if}
</section>
<SyncWindows />

<style lang="postcss">
  @reference "tailwindcss";

  .sync {
    @apply flex flex-col gap-0.5 border-t border-white/5 pt-3;
  }
</style>
