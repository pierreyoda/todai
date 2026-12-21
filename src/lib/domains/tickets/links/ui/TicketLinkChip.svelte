<script lang="ts">
import { useIsFetching } from "@tanstack/svelte-query";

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

let open = $state(false);
let chip = $state<HTMLElement>();
</script>

{#if withDetails}
  <LinkChip
    {link}
    state={linkState}
    {iconVariant}
    {status}
    active={open}
    bind:ref={chip}
    onclick={() => (open = !open)}
  />
  {#if provider === "github"}
    <GitHubLinkPopover bind:open {link} {ticket} anchor={chip} />
  {:else if provider === "notion"}
    <NotionLinkPopover bind:open {link} {ticket} anchor={chip} />
  {/if}
{:else}
  <LinkChip {link} />
{/if}
