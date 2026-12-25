<script lang="ts">
import type { ClassValue } from "svelte/elements";
import { openLink } from "#domains/tickets";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import IconArrowTopRightOnSquare from "#shared/ui/icons/IconArrowTopRightOnSquare.svelte";
import type { RecapTicket } from "../model/types";

/** Opens the page of a ticket in Notion: nothing for those without one. */
type OpenPageButtonProps = {
  ticket: RecapTicket;
  class?: ClassValue;
};
const { ticket, class: extraClass }: OpenPageButtonProps = $props();

const url = $derived(ticket.page?.url);
</script>

{#if url}
  <IconButton
    icon={IconArrowTopRightOnSquare}
    label={`Open “${ticket.title}” in Notion`}
    size="xs"
    class={extraClass}
    onclick={() => openLink(url)}
  />
{/if}
