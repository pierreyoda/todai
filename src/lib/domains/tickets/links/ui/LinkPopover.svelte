<script lang="ts">
import { type Snippet, untrack } from "svelte";
import { type Provider, providerInfo } from "#core/integrations";
import Button from "#shared/ui/atoms/Button.svelte";
import Divider from "#shared/ui/atoms/Divider.svelte";
import Heading from "#shared/ui/atoms/Heading.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import IconArrowTopRightOnSquare from "#shared/ui/icons/IconArrowTopRightOnSquare.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Popover, {
  type PopoverTriggerAttributes,
} from "#shared/ui/organisms/Popover.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { formatRelativeTime } from "#shared/utils/timestamps.ts";
import {
  createRefreshTicketLinkMutation,
  createRemoveTicketLinkMutation,
} from "../api/mutations";
import { openLink } from "../api/openLink";
import { describeProblem, linkStatusWords } from "../model/statuses";
import type { ItemState, LinkFetchError, TicketLink } from "../model/types";
import LinkKindIcon from "./LinkKindIcon.svelte";
import LinkStatusWord from "./LinkStatusWord.svelte";

/** A link's details, whatever its provider: what's particular to the provider comes from its own popover (e.g. `GitHubLinkPopover`). */
type LinkPopoverProps = {
  /** Bindable. */
  open?: boolean;
  /** A ticket's link, fetched from `provider`. */
  link: TicketLink;
  provider: Provider;
  /** What opens it: its chip. */
  trigger: Snippet<[PopoverTriggerAttributes]>;
  /** Where its item stands, once known: picks and colors its icon. */
  iconState?: ItemState;
  /** A Notion link's, once known: a whole database rather than a page. */
  iconVariant?: "database";
  /** Where its item is, next to its icon: e.g. its repository. */
  where: Snippet;
  /** Right after it, e.g. a button to copy its ID. */
  whereAction?: Snippet;
  /** After its status words, e.g. a pull request's branches. */
  extras?: Snippet;
  /** Why its provider has nothing to tell about it, in a sentence. */
  fetchErrorNotice: Snippet<[LinkFetchError]>;
  /** Its details, once fetched: a `DescriptionList`, divided. */
  details?: Snippet;
};
let {
  open = $bindable(false),
  link,
  provider,
  trigger,
  iconState,
  iconVariant,
  where,
  whereAction,
  extras,
  fetchErrorNotice,
  details,
}: LinkPopoverProps = $props();

const refresh = createRefreshTicketLinkMutation();
const remove = createRemoveTicketLinkMutation();

const info = $derived(providerInfo(provider));
const title = $derived(link.snapshot?.title || link.label);
const words = $derived(linkStatusWords(link));
const refreshProblem = $derived.by(() => {
  const problem = refresh.data?.problems[provider];
  return problem && describeProblem(provider, problem);
});

// What the last refresh ran into is only worth showing until closed
$effect(() => {
  if (open) untrack(() => refresh.reset());
});
</script>

{#snippet header()}
  <Stack gap="sm">
    <Inline gap="sm">
      <LinkKindIcon kind={link.kind} state={iconState} variant={iconVariant} />
      <Text as="span" size="small" level="muted" tabular truncate>
        {@render where()}
      </Text>
      {@render whereAction?.()}
      <IconButton
        icon={IconArrowPath}
        label={`Refresh from ${info.name}`}
        pending={refresh.isPending}
        class="ml-auto"
        onclick={() => refresh.mutate(link)}
      />
    </Inline>
    <Heading level={2} size="control">{title}</Heading>
    {#if words.length > 0}
      <Inline gap="sm" wrap>
        {#each words as word (word.word)}
          <LinkStatusWord status={word} look="pill" />
        {/each}
        {@render extras?.()}
      </Inline>
    {/if}
  </Stack>
{/snippet}

{#snippet footer()}
  <Inline gap="sm">
    <!-- Announced as it's refreshed, then fetched -->
    <Text as="span" size="small" level="muted" role="status" class="flex-1">
      {#if refresh.isPending}
        Refreshing…
      {:else if link.fetchedAt}
        Fetched {formatRelativeTime(link.fetchedAt).toLowerCase()}
      {:else}
        Not fetched yet
      {/if}
    </Text>
    {#if !link.fromNotion}
      <Button
        variant="ghost"
        tone="danger"
        size="sm"
        disabled={remove.isPending}
        onclick={() => remove.mutate(link, { onSuccess: () => (open = false) })}
      >
        Remove link
      </Button>
    {/if}
    <Button
      variant="secondary"
      size="sm"
      href={link.url}
      iconEnd={IconArrowTopRightOnSquare}
      onclick={(event) => {
        event.preventDefault();
        openLink(link.url);
      }}
    >
      Open {info.where}
    </Button>
  </Inline>
{/snippet}

<Popover bind:open {trigger} label={title} {header} {footer} padding="none">
  {#if link.fetchError || refreshProblem || refresh.isError || remove.isError}
    <Stack gap="sm" class="mx-3 mb-3">
      {#if link.fetchError}
        <InlineMessage tone="warning" role="alert">
          {@render fetchErrorNotice(link.fetchError)}
        </InlineMessage>
      {/if}
      {#if refreshProblem}
        <InlineMessage tone="warning" role="alert">
          {refreshProblem.detail}
        </InlineMessage>
      {/if}
      {#if refresh.isError}
        <ErrorBanner
          title="Could not refresh it"
          error={refresh.error}
          onDismiss={() => refresh.reset()}
        />
      {/if}
      {#if remove.isError}
        <ErrorBanner
          title="Could not remove the link"
          error={remove.error}
          onDismiss={() => remove.reset()}
        />
      {/if}
    </Stack>
  {/if}
  {#if details}
    <Divider strength="subtle" />
    {@render details()}
  {/if}
</Popover>
