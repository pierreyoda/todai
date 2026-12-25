<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { NotionColorDot } from "#core/integrations";
import CopyButton from "#shared/ui/molecules/CopyButton.svelte";
import { formatRelativeTime } from "#shared/utils/timestamps.ts";
import type { Ticket } from "../../model/types";
import { notionDoneRulesQueryOptions } from "../api/queries";
import { formatDue } from "../model/notion";
import { DEFAULT_RULE, describeRule } from "../model/rules";
import type { TicketLink } from "../model/types";
import LinkDetailsRow from "./LinkDetailsRow.svelte";
import LinkPopover from "./LinkPopover.svelte";
import NotionDoneRuleModal from "./NotionDoneRuleModal.svelte";

/** A Notion page's (or database's) details, as linked to a ticket. */
type NotionLinkPopoverProps = {
  /** Bindable. */
  open: boolean;
  /** A Notion link of `ticket`. */
  link: TicketLink;
  ticket: Ticket;
  /** What it's shown next to: its chip. */
  anchor: HTMLElement | undefined;
};
let {
  open = $bindable(),
  link,
  ticket,
  anchor,
}: NotionLinkPopoverProps = $props();

const snapshot = $derived(
  link.snapshot?.type === "notion_page" ||
    link.snapshot?.type === "notion_database"
    ? link.snapshot
    : undefined,
);
const page = $derived(snapshot?.type === "notion_page" ? snapshot : undefined);
const isDatabase = $derived(snapshot?.type === "notion_database");

// When its database's pages are done: as its rule tells, if it has one
const rules = createQuery(() => notionDoneRulesQueryOptions);
const database = $derived(page?.database);
const rule = $derived(
  database &&
    rules.data?.find((rule) => rule.dataSourceId === database.dataSourceId),
);
let showRule = $state(false);
</script>

{#snippet where()}
  {#if isDatabase}
    Notion database
  {:else}
    Notion page
    {#if page?.database?.title}
      · {page.database.title}
    {/if}
    {#if page?.uniqueId}
      · <span class="tabular-nums">{link.label}</span>
    {/if}
  {/if}
{/snippet}

{#snippet copyId()}
  <CopyButton value={link.label} class="-ml-1.5" />
{/snippet}

{#snippet extras()}
  {#if page}
    {#each page.tags as tag (tag.name)}
      <span class="tag">
        <NotionColorDot color={tag.color} />
        {tag.name}
      </span>
    {/each}
  {/if}
{/snippet}

{#snippet fetchErrorNotice()}
  Notion doesn't let this workspace's token see it: it may be someone else's
  private page, in another Notion workspace than the token's, or deleted for
  good.
{/snippet}

{#snippet details()}
  {#if snapshot?.inTrash}
    <LinkDetailsRow label="Trash">
      It's in Notion's trash: restore it there{link.fromNotion ? "." : ", or remove the link."}
    </LinkDetailsRow>
  {/if}
  {#if page}
    {#if page.assignees.length > 0}
      <LinkDetailsRow
        label={page.assignees.length > 1 ? "Assignees" : "Assignee"}
      >
        {page.assignees.join(", ")}
      </LinkDetailsRow>
    {/if}
    {#if page.due}
      <LinkDetailsRow label="Due">{formatDue(page.due)}</LinkDetailsRow>
    {/if}
  {/if}
  {#if database}
    <LinkDetailsRow label="Done when">
      <span>{rule ? describeRule(rule) : DEFAULT_RULE}</span>
      {#if rule?.ofChantiers}
        <span class="text-slate-400">· from the setup of its database</span>
      {:else}
      <button
        type="button"
        class="change"
        onclick={() => {
          // Closed first: the modal isn't within it
          open = false;
          showRule = true;
        }}
      >
        Change…
      </button>
      {/if}
    </LinkDetailsRow>
  {/if}
  {#if snapshot}
    <LinkDetailsRow label="Updated">
      {formatRelativeTime(snapshot.lastEditedAt)}
    </LinkDetailsRow>
  {/if}
{/snippet}

<LinkPopover
  bind:open
  {link}
  {ticket}
  provider="notion"
  {anchor}
  iconVariant={isDatabase ? "database" : undefined}
  {where}
  whereAction={page?.uniqueId ? copyId : undefined}
  {extras}
  {fetchErrorNotice}
  details={snapshot ? details : undefined}
/>
{#if database}
  <NotionDoneRuleModal
    bind:show={showRule}
    dataSourceId={database.dataSourceId}
    databaseTitle={database.title}
  />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .tag {
    @apply inline-flex items-center gap-1 text-xs/4 text-slate-300;
  }

  .change {
    @apply ml-1.5 rounded-sm text-xs/5 font-medium text-pink-400 underline underline-offset-2 hover:text-pink-300;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }
</style>
