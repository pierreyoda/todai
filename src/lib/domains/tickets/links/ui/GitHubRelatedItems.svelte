<script lang="ts">
import Text from "#shared/ui/atoms/Text.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import type { Ticket } from "../../model/types";
import { stateStatus } from "../model/github";
import { hasLink } from "../model/links";
import type { RelatedItem } from "../model/types";
import LinkChip from "./LinkChip.svelte";

/** The pull requests or issues a pull request or issue mentions, e.g. the issues it closes. */
type GitHubRelatedItemsProps = {
  items: readonly RelatedItem[];
  /** The ticket whose link mentions them. */
  ticket: Ticket;
};
const { items, ticket }: GitHubRelatedItemsProps = $props();
</script>

<List {items} itemKey={({ url }) => url} gap="xs">
  {#snippet item(related)}
    <Inline as="li" gap="sm" wrap>
      <LinkChip
        link={related}
        state={related.state}
        status={stateStatus(related.state)}
      />
      {#if hasLink(ticket.links, related.url)}
        <Text as="span" size="small" level="muted">Already on this ticket</Text>
      {/if}
    </Inline>
  {/snippet}
</List>
