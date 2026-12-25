<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import Code from "#shared/ui/atoms/Code.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ButtonGroup from "#shared/ui/molecules/ButtonGroup.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import DescriptionList from "#shared/ui/molecules/DescriptionList.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import List from "#shared/ui/organisms/List.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { formatDateTime } from "#shared/utils/timestamps.ts";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { createDiscardChangesMutation } from "../api/mutations";
import { openOnGitHub } from "../api/openOnGitHub";
import { syncStatusQueryOptions } from "../api/queries";
import { countOf } from "../model/changes";
import { syncWindows } from "../state/syncWindows.svelte";

/** Where the synchronization of the active workspace stands, on its team's page. */

const status = createQuery(() => syncStatusQueryOptions);
const discard = createDiscardChangesMutation({
  onSuccess: () => toasts.show("Changes given up: a backup has them"),
});
</script>

{#snippet pullRequest(url: string, label: string)}
  <Link
    href={url}
    onclick={(event) => {
      event.preventDefault();
      openOnGitHub(url);
    }}>{label}</Link
  >
{/snippet}

{#if status.isError}
  <ErrorBanner
    title="Could not tell where the synchronization stands"
    error={status.error}
  />
{:else if status.data}
  {@const { proposal, conflicts, incorrect, toPush, inReview, lastPulledAt } =
    status.data}
  {#snippet reviewed()}
    {countOf(inReview, "changed item")}, in
    {@render pullRequest(proposal?.url ?? "", "your pull request")}
  {/snippet}
  <Section aria-label="Synchronization" gap="lg" divided>
    <!-- As wide as the team's -->
    <DescriptionList
      labelWidth="md"
      items={[
        {
          label: "Last pull",
          value: lastPulledAt ? formatDateTime(lastPulledAt) : "Never",
        },
        {
          label: "To push",
          value: toPush > 0 ? countOf(toPush, "changed item") : "Nothing",
        },
        ...(proposal?.state === "open"
          ? [{ label: "In review", value: reviewed }]
          : []),
      ]}
    />

    {#if proposal?.state === "open" && proposal.isOutdated}
      <InlineMessage tone="warning" title="Your pull request is out of date">
        Your team changed the same items since. Push again to update it.
      </InlineMessage>
    {:else if proposal?.state === "closed"}
      <InlineMessage tone="warning">
        {#snippet title()}
          {@render pullRequest(proposal.url, "Your pull request")} was closed
          without being merged
        {/snippet}
        Your changes are still here. Push them again, or give them up: its items
        get your team's version, and those that your team doesn't have are
        deleted. A backup is made first.
        {#snippet action()}
          <ConfirmButton
            variant="secondary"
            size="sm"
            disabled={discard.isPending}
            onclick={() => discard.mutate()}
          >
            Give up the changes
          </ConfirmButton>
        {/snippet}
      </InlineMessage>
    {/if}
    {#if discard.isError}
      <ErrorBanner
        title="Could not give up the changes"
        error={discard.error}
        onDismiss={() => discard.reset()}
      />
    {/if}
    {#if conflicts > 0}
      <InlineMessage
        tone="warning"
        title={`${countOf(conflicts, "conflict")} to resolve`}
      >
        You and your team changed the same things.
        {#snippet action()}
          <Button
            variant="secondary"
            size="sm"
            onclick={() => syncWindows.open("conflicts")}
          >
            Resolve…
          </Button>
        {/snippet}
      </InlineMessage>
    {/if}
    {#if incorrect.length > 0}
      <InlineMessage
        tone="warning"
        title={`${countOf(incorrect.length, "incorrect file")} ignored`}
      >
        todai can't read these files of the team's folder. It never replaces
        them: fix them on GitHub, then pull again.
        <ScrollArea label="Incorrect files" class="mt-2 max-h-48">
          <List gap="sm">
            {#each incorrect as { path, cause } (path)}
              <Stack as="li" gap="xs" align="start">
                <Code wrap>{path}</Code>
                <Text size="small">{cause}</Text>
              </Stack>
            {/each}
          </List>
        </ScrollArea>
      </InlineMessage>
    {/if}

    <ButtonGroup>
      <Button size="sm" onclick={() => syncWindows.open("pull")}>Pull</Button>
      <Button
        variant="secondary"
        size="sm"
        onclick={() => syncWindows.open("push")}
      >
        Push…
      </Button>
    </ButtonGroup>
  </Section>
{/if}
