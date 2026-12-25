<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import { providerInfo } from "#core/integrations";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import Icon from "#shared/ui/atoms/Icon.svelte";
import Kbd from "#shared/ui/atoms/Kbd.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import Popover from "#shared/ui/organisms/Popover.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { createAddTicketMutation } from "../api/mutations";
import { createAddTicketFromLinkMutation } from "../links/api/mutations";
import {
  fetchLinkPreview,
  fetchParsedLink,
  linkPreviewQueryOptions,
  parseLinkQueryOptions,
} from "../links/api/queries";
import { itemState } from "../links/model/github";
import { itemWhere, linkProvider, mayBeLink } from "../links/model/links";
import { linkStatusWords } from "../links/model/statuses";
import type { ParsedLink } from "../links/model/types";
import LinkKindIcon from "../links/ui/LinkKindIcon.svelte";
import LinkStatusWord from "../links/ui/LinkStatusWord.svelte";
import { planningOf } from "../model/scopes";
import type { TicketScope } from "../model/types";

type TicketCreateSectionProps = {
  /** The view it creates tickets in. */
  scope: TicketScope;
};
const { scope }: TicketCreateSectionProps = $props();

/** How long creating a ticket from a link waits for its provider's answer, before titling it after the link instead. */
const PREVIEW_WAIT_MS = 2000;

const listboxId = $props.id();
let field = $state<HTMLInputElement>();
let title = $state("");
const createTicket = createAddTicketMutation({ onSuccess: () => (title = "") });
const addFromLink = createAddTicketFromLinkMutation(() => scope);

// A pasted link to an item of a provider (e.g. a GitHub pull request) can become a ticket titled after it, with its
// link, unless turned off
const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const offered = $derived(!!activeWorkspace.data?.linksPasteToCreate);
const typed = $derived(title.trim());
const linkTyped = $derived(offered && mayBeLink(typed));
const parsed = createQuery(() => ({
  ...parseLinkQueryOptions(typed),
  enabled: linkTyped,
}));
const recognized = $derived(
  linkTyped && parsed.data && linkProvider(parsed.data)
    ? parsed.data
    : undefined,
);
const provider = $derived(recognized && linkProvider(recognized));
const info = $derived(provider && providerInfo(provider));
const connected = $derived(
  !!provider && isConnected(activeWorkspace.data, provider),
);
const previewed = createQuery(() => ({
  ...linkPreviewQueryOptions(recognized?.url ?? ""),
  enabled: connected && !!recognized,
}));
const preview = $derived(
  connected && recognized && previewed.data?.link ? previewed.data : undefined,
);
const link = $derived(preview?.link ?? recognized);
const snapshot = $derived(preview?.snapshot);
const githubSnapshot = $derived(
  snapshot?.type === "pull_request" || snapshot?.type === "issue"
    ? snapshot
    : undefined,
);
const words = $derived(preview ? linkStatusWords(preview) : []);
const lookingUp = $derived(connected && !!recognized && previewed.isPending);
/** Waiting for its provider's answer, once asked to create the ticket. */
let waiting = $state(false);
const linkTitle = $derived.by(() => {
  if (!link) return "";
  if (snapshot) return snapshot.title;
  return lookingUp || waiting ? `Looking up ${itemWhere(link)}…` : link.label;
});

/** What was typed when the suggestions were dismissed (Escape), until it changes. */
let dismissed = $state<string | null>(null);
const suggesting = $derived(!!link && dismissed !== typed);
/** The suggestion picked by Enter. */
let active = $state<"link" | "plain">("link");
$effect(() => {
  if (!suggesting) active = "link";
});
const busy = $derived(
  createTicket.isPending || addFromLink.isPending || waiting,
);

const createPlain = () => {
  if (busy || !typed) return;
  createTicket.mutate({ planning: planningOf(scope), title });
};

/** Creates a ticket with the link `target`, titled after its item (e.g. a pull request) if its provider answers in time. */
const createFromLink = async (target: ParsedLink) => {
  if (busy) return;
  const known =
    preview?.link.url === target.url || recognized?.url === target.url
      ? preview
      : undefined;
  let url = known?.link.url ?? target.url;
  let named = known?.snapshot?.title;
  const targetProvider = linkProvider(target);
  if (
    !named &&
    !known &&
    targetProvider &&
    isConnected(activeWorkspace.data, targetProvider)
  ) {
    // A moment for its provider to answer, rather than titling the ticket after the link's number
    waiting = true;
    const answer = await Promise.race([
      fetchLinkPreview(target.url).catch(() => undefined),
      new Promise<undefined>((resolve) =>
        setTimeout(() => resolve(undefined), PREVIEW_WAIT_MS),
      ),
    ]);
    waiting = false;
    named = answer?.snapshot?.title;
    url = answer?.link.url ?? url;
  }
  addFromLink.mutate({ url, title: named }, { onSuccess: () => (title = "") });
};

const onsubmit = async (event: SubmitEvent) => {
  event.preventDefault();
  if (suggesting && link) {
    if (active === "link") createFromLink(link);
    else createPlain();
    return;
  }
  // Submitted right after pasting a link, before it's recognized: created from it, as it would have been suggested
  if (linkTyped && dismissed !== typed && !parsed.isFetched) {
    const target = await fetchParsedLink(typed).catch(() => undefined);
    if (target && linkProvider(target)) {
      createFromLink(target);
      return;
    }
  }
  createPlain();
};

const onkeydown = (event: KeyboardEvent) => {
  if (!suggesting) return;
  switch (event.key) {
    case "ArrowDown":
    case "ArrowUp":
      event.preventDefault();
      active = active === "link" ? "plain" : "link";
      break;
    case "Enter":
      event.preventDefault();
      if (event.shiftKey || active === "plain" || !link) createPlain();
      else createFromLink(link);
      break;
    case "Escape":
      event.preventDefault();
      dismissed = typed;
      break;
  }
};
</script>

<Stack as="form" gap="xs" class="m-2" {onsubmit}>
  <FieldText
    label="New ticket"
    hideLabel
    placeholder="Add a new ticket"
    autocomplete="off"
    role="combobox"
    aria-autocomplete="list"
    aria-expanded={suggesting}
    aria-controls={suggesting ? listboxId : undefined}
    aria-activedescendant={suggesting ? `${listboxId}-${active}` : undefined}
    bind:value={title}
    bind:ref={field}
    {onkeydown}
    onblur={() => (dismissed = typed)}
    onfocus={() => (dismissed = null)}
  />
  <!-- What the keys do, for screen readers: the suggestions only show it with key caps -->
  <VisuallyHidden role="status">
    {#if suggesting}
      Enter creates a ticket from this link, Shift+Enter keeps the URL as its
      title.
    {/if}
  </VisuallyHidden>
  <Popover
    open={suggesting}
    anchor={field}
    manual
    size="anchor"
    padding="xs"
    role={undefined}
    tabindex={undefined}
  >
    <div
      id={listboxId}
      role="listbox"
      aria-label="Create a ticket from this link"
    >
      {#if link}
        {@render option("link", linkOption, () => createFromLink(link))}
        {@render option("plain", plainOption, createPlain)}
      {/if}
    </div>
  </Popover>
  {#if createTicket.isError}
    <InlineMessage tone="danger" variant="plain">
      {String(createTicket.error)}
    </InlineMessage>
  {/if}
  {#if addFromLink.isError}
    <InlineMessage tone="danger" variant="plain">
      {String(addFromLink.error)}
    </InlineMessage>
  {/if}
</Stack>

<!-- Picked with the keyboard from the field, as a combobox's options; clicked without taking the focus from it -->
{#snippet option(id: typeof active, content: Snippet<[boolean]>, onPick: () => void)}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <div
    id={`${listboxId}-${id}`}
    role="option"
    tabindex="-1"
    aria-selected={active === id}
    onpointerenter={() => (active = id)}
    onmousedown={(event) => event.preventDefault()}
    onclick={onPick}
  >
    {@render content(active === id)}
  </div>
{/snippet}

{#snippet linkOption(selected: boolean)}
  {#if link}
    <ListItem as="div" {selected} truncate={false} align="start" title={linkTitle}>
      {#snippet leading()}
        <LinkKindIcon
          kind={link.kind}
          state={githubSnapshot && itemState(githubSnapshot)}
          variant={snapshot?.type === "notion_database" ? "database" : undefined}
        />
      {/snippet}
      {#snippet detail()}
        {#if snapshot}
          New ticket, linked to <Text as="span" size="small" weight="medium" tabular>{link.label}</Text>
          <!-- On one line: whitespace would show between the words -->
          {#each words as word (word.word)}{" · "}<LinkStatusWord status={word} look="word" />{/each}
        {:else if lookingUp || waiting}
          Press Enter now if you like: the ticket is titled after it if
          {info?.name} answers in a moment, or “{link.label}” otherwise.
        {:else}
          New ticket, linked to {link.label}.
          {#if !connected}
            This workspace isn't connected to {info?.name}, so the title comes
            from the URL: rename it as you like.
          {:else if preview?.fetchError}
            This workspace's {info?.name} account can't see it, so the title
            comes from the URL.
          {:else}
            {info?.name} couldn't be asked, so the title comes from the URL.
          {/if}
        {/if}
      {/snippet}
      {#snippet trailing()}<Kbd keys="↵" aria-hidden="true" />{/snippet}
    </ListItem>
  {/if}
{/snippet}

{#snippet plainOption(selected: boolean)}
  <ListItem
    as="div"
    {selected}
    align="start"
    title="Keep the URL as the title"
    detail="Plain text, no link attached"
  >
    {#snippet leading()}<Icon icon={IconDocumentText} />{/snippet}
    {#snippet trailing()}<Kbd keys="⇧↵" aria-hidden="true" />{/snippet}
  </ListItem>
{/snippet}
