<script lang="ts">
import IconButton, {
  type IconButtonProps,
} from "#shared/ui/atoms/IconButton.svelte";
import IconArrowTopRightOnSquare from "#shared/ui/icons/IconArrowTopRightOnSquare.svelte";
import { openLink } from "../../links/api/openLink";
import type { Ticket } from "../../model/types";
import { pageLinkOf } from "../model/synced";

/** Opens the page of a synced ticket in Notion: nothing for the other tickets. */
type OpenInNotionButtonProps = Pick<IconButtonProps, "size" | "class"> & {
  ticket: Pick<Ticket, "title" | "notion" | "links">;
};
const { ticket, size, class: extraClass }: OpenInNotionButtonProps = $props();

const url = $derived(pageLinkOf(ticket)?.url);
</script>

{#if url}
  <IconButton
    icon={IconArrowTopRightOnSquare}
    label={`Open “${ticket.title}” in Notion`}
    {size}
    class={extraClass}
    onclick={() => openLink(url)}
  />
{/if}
