<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";

import { providerInfo } from "#core/integrations";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import Icon from "#shared/ui/atoms/Icon.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconLink from "#shared/ui/icons/IconLink.svelte";
import HoverCard from "#shared/ui/organisms/HoverCard.svelte";
import List from "#shared/ui/organisms/List.svelte";
import { itemState } from "../model/github";
import { formatLinksCount, linkProvider } from "../model/links";
import { linkStatus } from "../model/statuses";
import type { TicketLink } from "../model/types";
import LinkChip from "./LinkChip.svelte";

/** A ticket's links, in little: their count, then their list on hover or click. */
type LinksMarkerProps = {
  links: readonly TicketLink[];
  /** The ticket's title, which names the list. */
  title: string;
};
const { links, title }: LinksMarkerProps = $props();

// With their status, as last fetched, through the workspace's connection to their provider: the calendar never fetches
// them
const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const connected = (link: TicketLink) => {
  const provider = linkProvider(link);
  return !!provider && isConnected(activeWorkspace.data, provider);
};
/** Where they're all opened, if on the same provider. */
const where = $derived.by(() => {
  const provider = links[0] && linkProvider(links[0]);
  return provider && links.every((link) => linkProvider(link) === provider)
    ? providerInfo(provider).where
    : "in your browser";
});
</script>

<HoverCard
  label={`Links of ${title}`}
  header={formatLinksCount(links.length)}
  size="content"
>
  {#snippet trigger(attributes)}
    <Button
      variant="ghost"
      size="xs"
      aria-label={formatLinksCount(links.length)}
      {...attributes}
    >
      <Icon icon={IconLink} size="xs" tone="neutral" />
      {#if links.length > 1}
        <Text as="span" size="caption" level="muted" tabular aria-hidden="true">
          {links.length}
        </Text>
      {/if}
    </Button>
  {/snippet}
  <List items={links} gap="xs">
    {#snippet item(link)}
      <li class="flex">
        <LinkChip
          {link}
          state={connected(link) &&
          (link.snapshot?.type === "pull_request" || link.snapshot?.type === "issue")
            ? itemState(link.snapshot)
            : undefined}
          iconVariant={connected(link) && link.snapshot?.type === "notion_database"
            ? "database"
            : undefined}
          status={connected(link) ? linkStatus(link) : null}
        />
      </li>
    {/snippet}
  </List>
  {#snippet footer()}
    <Text size="small" level="muted">Click one to open it {where}</Text>
  {/snippet}
</HoverCard>
