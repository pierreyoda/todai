<script lang="ts">
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { openLink } from "../links/api/openLink";
import type { Ticket } from "../model/types";
import { pageLinkOf, STATUS_FROM_NOTION } from "../sync/model/synced";

/** Completes or reopens a ticket, unless it's synced: its status then comes from Notion, as it tells when clicked. */
type TicketCheckboxProps = {
  item: Ticket;
  /** For screen readers only. */
  label: string;
  /** Bindable. */
  completed: boolean;
  onToggle: (completed: boolean) => void;
};
let {
  item,
  label,
  completed = $bindable(),
  onToggle,
}: TicketCheckboxProps = $props();

const tellWhy = (event: MouseEvent) => {
  event.preventDefault();
  const url = pageLinkOf(item)?.url;
  toasts.show(
    STATUS_FROM_NOTION,
    url
      ? { action: { label: "Open in Notion", onClick: () => openLink(url) } }
      : {},
  );
};
</script>

{#if item.notion}
  <!-- Not disabled, for a click to tell why it does nothing -->
  <Checkbox
    aria-label={label}
    checked={completed}
    aria-disabled="true"
    title={STATUS_FROM_NOTION}
    shape="round"
    onclick={tellWhy}
  />
{:else}
  <Checkbox
    aria-label={label}
    bind:checked={completed}
    shape="round"
    onchange={(event) => onToggle(event.currentTarget.checked)}
  />
{/if}
