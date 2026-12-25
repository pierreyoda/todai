<script lang="ts">
import Button, { type ButtonProps } from "#shared/ui/atoms/Button.svelte";
import IconArrowTopRightOnSquare from "#shared/ui/icons/IconArrowTopRightOnSquare.svelte";
import { openLink } from "../../links/api/openLink";
import type { Ticket } from "../../model/types";
import { pageLinkOf } from "../model/synced";

/** Opens the page of a synced ticket in Notion: nothing for the other tickets. */
type OpenInNotionButtonProps = Pick<ButtonProps, "size" | "class"> & {
  ticket: Pick<Ticket, "title" | "notion" | "links">;
};
const { ticket, size, class: extraClass }: OpenInNotionButtonProps = $props();

const url = $derived(pageLinkOf(ticket)?.url);
</script>

{#if url}
  <Button
    variant="ghost"
    {size}
    class={extraClass}
    title="Open in Notion"
    aria-label={`Open “${ticket.title}” in Notion`}
    onclick={() => openLink(url)}
  >
    <IconArrowTopRightOnSquare />
  </Button>
{/if}
