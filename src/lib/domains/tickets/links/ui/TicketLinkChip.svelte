<script lang="ts">
import { useIsFetching } from "@tanstack/svelte-query";

import type { PopoverTriggerAttributes } from "#shared/ui/organisms/Popover.svelte";
import type { Ticket } from "../../model/types";
import { linkStatusKeys } from "../api/queries";
import { itemState } from "../model/github";
import { linkProvider } from "../model/links";
import { linkStatus } from "../model/statuses";
import type { TicketLink } from "../model/types";
import GitHubLinkPopover from "./GitHubLinkPopover.svelte";
import LinkChip from "./LinkChip.svelte";
import NotionLinkPopover from "./NotionLinkPopover.svelte";

type TicketLinkChipProps = {
  link: TicketLink;
  ticket: Ticket;
  /** Whether the active workspace is connected to the link's provider, if any: its item then shows its status. */
  connected: boolean;
};
const { link, ticket, connected }: TicketLinkChipProps = $props();

// Shown as loading while fetched for the first time
const refreshing = useIsFetching({ queryKey: linkStatusKeys.all });
const provider = $derived(linkProvider(link));
const withDetails = $derived(connected && provider !== undefined);
const status = $derived.by(() => {
  if (!withDetails) return null;
  return linkStatus(link) ?? (refreshing.current > 0 ? "loading" : null);
});
const snapshot = $derived(withDetails ? link.snapshot : undefined);
const linkState = $derived(
  snapshot && (snapshot.type === "pull_request" || snapshot.type === "issue")
    ? itemState(snapshot)
    : undefined,
);
const iconVariant = $derived(
  snapshot?.type === "notion_database" ? "database" : undefined,
);
</script>

{#snippet trigger(attributes: PopoverTriggerAttributes)}
  <LinkChip
    {link}
    state={linkState}
    {iconVariant}
    {status}
    detailsTrigger={attributes}
  />
{/snippet}

{#if !withDetails}
  <LinkChip {link} />
{:else if provider === "github"}
  <GitHubLinkPopover {link} {ticket} {trigger} />
{:else if provider === "notion"}
  <NotionLinkPopover {link} {trigger} />
{/if}
