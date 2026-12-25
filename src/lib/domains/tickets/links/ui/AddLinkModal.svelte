<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { untrack } from "svelte";
import { providerInfo } from "#core/integrations";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import Icon from "#shared/ui/atoms/Icon.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { goto } from "$app/navigation";
import type { Ticket } from "../../model/types";
import { createAddTicketLinksMutation } from "../api/mutations";
import { linkPreviewQueryOptions, parseLinkQueryOptions } from "../api/queries";
import { closingPullRequest, itemState } from "../model/github";
import {
  hasLink,
  linkItemName,
  linkKindName,
  linkProvider,
} from "../model/links";
import { formatDue } from "../model/notion";
import { describeProblem, linkStatusWords } from "../model/statuses";
import type { ParsedLink } from "../model/types";
import LinkChip from "./LinkChip.svelte";
import LinkKindIcon from "./LinkKindIcon.svelte";
import LinkStatusWord from "./LinkStatusWord.svelte";

type AddLinkModalProps = {
  /** Bindable. */
  show: boolean;
  ticket: Ticket;
};
let { show = $bindable(), ticket }: AddLinkModalProps = $props();

let input = $state<HTMLInputElement>();
let url = $state("");
/** `url`, trimmed, once typing pauses: what's recognized. */
let typedUrl = $state("");
$effect(() => {
  const value = url.trim();
  const timeout = setTimeout(() => (typedUrl = value), 150);
  return () => clearTimeout(timeout);
});
/** Whether to also add the pull request closing the issue linked. */
let alsoAddClosing = $state(true);

const addLinks = createAddTicketLinksMutation(() => ticket);
const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);

// Blank each time it's opened, ready to paste into
$effect(() => {
  if (!show) return;
  untrack(() => {
    url = "";
    typedUrl = "";
    alsoAddClosing = true;
    addLinks.reset();
  });
  // Once the dialog is shown, which would otherwise focus its close button
  setTimeout(() => input?.focus());
});

const parsed = createQuery(() => ({
  ...parseLinkQueryOptions(typedUrl),
  enabled: typedUrl !== "",
}));
/** Whether what's recognized is what's typed, rather than what was typed a moment ago. */
const settled = $derived(typedUrl !== "" && typedUrl === url.trim());
const recognized = $derived(
  settled && parsed.isSuccess ? parsed.data : undefined,
);
const invalid = $derived(
  settled && parsed.isError ? String(parsed.error) : undefined,
);

// What its provider tells about it, through the workspace's connection
const provider = $derived(recognized && linkProvider(recognized));
const connected = $derived(
  !!provider && isConnected(activeWorkspace.data, provider),
);
const previewed = createQuery(() => ({
  ...linkPreviewQueryOptions(recognized?.url ?? ""),
  enabled: connected,
}));
const preview = $derived(
  connected && previewed.data?.link ? previewed.data : undefined,
);
const lookingUp = $derived(connected && previewed.isFetching && !preview);
const info = $derived(provider && providerInfo(provider));
/** Who GitHub's notices tell the workspace is connected as. */
const githubLogin = $derived(activeWorkspace.data?.githubLogin);
/** Where its provider says it is, e.g. a pull request pasted as an issue. */
const link = $derived(preview?.link ?? recognized);
const snapshot = $derived(preview?.snapshot);
const githubSnapshot = $derived(
  snapshot?.type === "pull_request" || snapshot?.type === "issue"
    ? snapshot
    : undefined,
);
const notionPage = $derived(
  snapshot?.type === "notion_page" ? snapshot : undefined,
);
const words = $derived(preview ? linkStatusWords(preview) : []);
const problem = $derived(
  provider && preview?.problem && describeProblem(provider, preview.problem),
);

const alreadyLinked = $derived(
  !!recognized &&
    (hasLink(ticket.links, recognized.url) ||
      (!!link && hasLink(ticket.links, link.url))),
);
const closing = $derived(closingPullRequest(githubSnapshot, ticket.links));
const urls = $derived.by(() => {
  const added = link?.url ?? url.trim();
  return closing && alsoAddClosing ? [added, closing.url] : [added];
});
// Not waiting for the recognition to settle: the backend checks the URL anyway
const canAdd = $derived(
  url.trim() !== "" && !invalid && !alreadyLinked && !addLinks.isPending,
);

const add = () => {
  if (!canAdd) return;
  addLinks.mutate(urls, { onSuccess: () => (show = false) });
};
</script>

{#snippet place(github: NonNullable<ParsedLink["github"]>)}
  · {github.owner}/{github.repo} #{github.number}
{/snippet}

<Modal title="Add a link" bind:show onSubmit={add}>
  <!-- Closer to the modal's title, which it completes -->
  <Text level="muted" truncate title={ticket.title} class="-mt-1">
    To “{ticket.title}”
  </Text>
  <FieldText
    label="URL"
    placeholder="A GitHub pull request or issue, a Notion page, or any link"
    autocomplete="off"
    spellcheck={false}
    error={invalid}
    bind:value={url}
    bind:ref={input}
  />
  {#if link && preview?.fetchError}
    <Card role="status" tone="warning" padding="md">
      <Inline align="start" gap="md">
        <Icon icon={IconExclamationTriangle} tone="warning" class="mt-0.5" />
        <Stack gap="xs" align="start">
          <Text size="small" level="muted" tabular>
            {linkKindName(link.kind)}
            {#if link.github}{@render place(link.github)}{/if}
          </Text>
          {#if link.notion}
            <Text level="strong" weight="semibold">
              This workspace's Notion token can't see it
            </Text>
            <Text size="small">
              {activeWorkspace.data?.name}'s token is {activeWorkspace.data
                ?.notion?.name ?? "its Notion user"}'s, who can't see this page:
              it may be someone else's private page, or in another Notion
              workspace. You can still add it here: it shows as “{link.label}”,
              without a status.
            </Text>
          {:else if preview.fetchError === "sso_required"}
            <Text level="strong" weight="semibold">
              Its organization requires single sign-on
            </Text>
            <Text size="small">
              Authorize the GitHub CLI's token for {link.github?.owner} on github.com
              to see its status. You can still add it: it shows as {link.label},
              without a status.
            </Text>
          {:else}
            <Text level="strong" weight="semibold">
              This workspace's GitHub account can't see it
            </Text>
            <Text size="small">
              {activeWorkspace.data?.name} is connected as {githubLogin}, who can't
              see {link.github?.owner}/{link.github?.repo}: it may be private, or
              belong in another workspace. You can still add it here: it shows as
              {link.label}, without a status.
            </Text>
          {/if}
          <Link
            size="small"
            href="/settings/integrations"
            onclick={(event) => {
              event.preventDefault();
              show = false;
              goto("/settings/integrations");
            }}
          >
            Check {activeWorkspace.data?.name}'s {info?.name} connection
          </Link>
        </Stack>
      </Inline>
    </Card>
  {:else if link}
    <Card role="status" padding="md">
      <Inline align="start" gap="md">
        <LinkKindIcon
          kind={link.kind}
          state={githubSnapshot && itemState(githubSnapshot)}
          variant={snapshot?.type === "notion_database" ? "database" : undefined}
          class="mt-0.5"
        />
        <Stack gap="xs">
          <Text size="small" level="muted" tabular>
            {linkItemName({ kind: link.kind, snapshot })}
            {#if link.github}
              {@render place(link.github)}
            {:else if notionPage?.database?.title}
              · {notionPage.database.title}
              {#if notionPage.uniqueId}
                · {link.label}
              {/if}
            {/if}
          </Text>
          {#if snapshot}
            <Text level="strong" weight="semibold">
              {snapshot.title || link.label}
            </Text>
            <Text size="small" level="muted">
              <!-- On one line: whitespace would show between the words -->
              {#each words as word, i (word.word)}{#if i > 0}{" · "}{/if}<LinkStatusWord status={word} look="word" />{/each}
              {#if snapshot.type === "issue"}
                {#each snapshot.labels as label (label.name)}
                  · {label.name}
                {/each}
                {#if snapshot.milestone}
                  · milestone {snapshot.milestone}
                {/if}
              {:else if notionPage}
                {#if notionPage.assignees.length > 0}
                  · {notionPage.assignees.join(", ")}
                {/if}
                {#if notionPage.due}
                  · due {formatDue(notionPage.due)}
                {/if}
              {/if}
            </Text>
          {:else if !provider}
            <Text level="strong" truncate title={link.url}>{link.url}</Text>
          {/if}
          {#if alreadyLinked}
            <Text size="small" tone="warning">Already on this ticket.</Text>
          {:else if lookingUp}
            <Text size="small" level="muted">Looking it up {info?.where}…</Text>
          {:else if !snapshot}
            <Inline gap="sm" wrap>
              <Text as="span" size="small" level="muted">
                {#if !provider}
                  Not a pull request, an issue or a Notion page: shown by its
                  domain,
                {:else}
                  Shown on the ticket as
                {/if}
              </Text>
              <LinkChip {link} />
            </Inline>
            {#if problem}
              <Text size="small" level="muted">
                Its status will show once {info?.name} can be asked:
                {problem.label.toLowerCase()}.
              </Text>
            {/if}
          {/if}
        </Stack>
      </Inline>
    </Card>
    {#if closing && !alreadyLinked}
      <FieldCheckbox
        label={`Also add ${closing.label}, the pull request that closes it`}
        bind:checked={alsoAddClosing}
      />
    {/if}
  {/if}
  {#if addLinks.isError}
    <ErrorBanner
      title={urls.length > 1 ? "Could not add the links" : "Could not add the link"}
      error={addLinks.error}
      onDismiss={() => addLinks.reset()}
    />
  {/if}
  {#snippet actions()}
    <Button variant="ghost" onclick={() => (show = false)}>Cancel</Button>
    <Button type="submit" disabled={!canAdd}>
      {urls.length > 1 ? `Add ${urls.length} links` : "Add link"}
    </Button>
  {/snippet}
</Modal>
