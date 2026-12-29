<script lang="ts">
import Code from "#shared/ui/atoms/Code.svelte";
import Icon from "#shared/ui/atoms/Icon.svelte";
import ProgressRing from "#shared/ui/atoms/ProgressRing.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import IconCheck from "#shared/ui/icons/IconCheck.svelte";
import IconRing from "#shared/ui/icons/IconRing.svelte";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import CopyButton from "#shared/ui/molecules/CopyButton.svelte";
import DescriptionList from "#shared/ui/molecules/DescriptionList.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { formatRelativeTime } from "#shared/utils/timestamps.ts";
import type { Ticket } from "../../model/types";
import {
  checkName,
  describeChecks,
  describeReview,
  notableChecks,
} from "../model/github";
import type { PullRequestSnapshot } from "../model/types";
import GitHubRelatedItems from "./GitHubRelatedItems.svelte";

/** A pull request's details, in its link's popover. */
type GitHubPullDetailsProps = {
  snapshot: PullRequestSnapshot;
  /** The ticket linked to it. */
  ticket: Ticket;
};
const { snapshot, ticket }: GitHubPullDetailsProps = $props();

const OUTCOMES = {
  passed: { word: "Passed", icon: IconCheck, tone: "success" },
  failed: { word: "Failed", icon: IconXMark, tone: "danger" },
  running: { word: "Running", icon: IconRing, tone: "warning" },
  skipped: { word: "Skipped", icon: IconRing, tone: "neutral" },
} as const;

const notable = $derived(snapshot.checks ? notableChecks(snapshot.checks) : []);
</script>

{#snippet branch()}
  <Inline as="span" gap="xs" align="start">
    <span class="min-w-0 flex-1">
      <Code wrap>{snapshot.headRef}</Code>
      <Text as="span" size="small" level="muted" class="block">
        into {snapshot.baseRef}
      </Text>
    </span>
    <!-- Not higher than the first line of its name -->
    <CopyButton value={snapshot.headRef} class="-my-1 -mr-1.5" />
  </Inline>
{/snippet}

{#snippet checks()}
  {#if snapshot.checks}
    {@const { passed, failed, running } = snapshot.checks}
    <Stack gap="xs">
      <Inline as="span" gap="sm">
        {#if passed + failed + running > 0}
          <ProgressRing
            segments={[
              { value: passed, tone: "success" },
              { value: failed, tone: "danger" },
              { value: running, tone: "warning" },
            ]}
          />
        {/if}
        {describeChecks(snapshot.checks)}
      </Inline>
      {#if notable.length > 0}
        <!-- Scrolls past about seven checks, the next one cut to show there's more -->
        <ScrollArea contained fade label="Checks" class="max-h-40">
          <List items={notable.map((check, id) => ({ ...check, id }))}>
            {#snippet item(check)}
              {@const outcome = OUTCOMES[check.outcome]}
              <Inline as="li" gap="sm">
                <Icon icon={outcome.icon} tone={outcome.tone} />
                <!-- Told by its icon, or else in words -->
                <VisuallyHidden>{outcome.word}:</VisuallyHidden>
                <Text as="span" truncate title={checkName(check)}>
                  {checkName(
                    check,
                  )}{#if check.outcome === "running" && check.startedAt},
                    started {formatRelativeTime(check.startedAt)}{/if}
                </Text>
              </Inline>
            {/snippet}
          </List>
        </ScrollArea>
      {/if}
    </Stack>
  {/if}
{/snippet}

{#snippet closes()}
  <GitHubRelatedItems items={snapshot.closes} {ticket} />
{/snippet}

{#snippet changes()}
  <Text as="span" tone="success" tabular>
    +{snapshot.additions}<VisuallyHidden>{" lines added,"}</VisuallyHidden>
  </Text>
  <Text as="span" tone="danger" tabular>
    −{snapshot.deletions}<VisuallyHidden>{" removed,"}</VisuallyHidden>
  </Text>
  · {snapshot.changedFiles}
  {snapshot.changedFiles === 1 ? "file" : "files"}
{/snippet}

<DescriptionList
  divided
  labelWidth="sm"
  items={[
    { label: "Branch", value: branch },
    ...(snapshot.checks ? [{ label: "Checks", value: checks }] : []),
    { label: "Review", value: describeReview(snapshot) },
    ...(snapshot.closes.length > 0 ? [{ label: "Closes", value: closes }] : []),
    { label: "Changes", value: changes },
    {
      label: "Updated",
      value: [
        formatRelativeTime(snapshot.updatedAt),
        snapshot.author && `by ${snapshot.author}`,
      ]
        .filter(Boolean)
        .join(" "),
    },
  ]}
/>
