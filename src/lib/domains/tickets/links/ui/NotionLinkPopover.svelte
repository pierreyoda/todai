<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import { NotionColorDot } from "#core/integrations";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import CopyButton from "#shared/ui/molecules/CopyButton.svelte";
import DescriptionList from "#shared/ui/molecules/DescriptionList.svelte";
import type { PopoverTriggerAttributes } from "#shared/ui/organisms/Popover.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { formatRelativeTime } from "#shared/utils/timestamps.ts";
import { notionDoneRulesQueryOptions } from "../api/queries";
import { formatDue } from "../model/notion";
import { DEFAULT_RULE, describeRule } from "../model/rules";
import type { TicketLink } from "../model/types";
import LinkPopover from "./LinkPopover.svelte";
import NotionDoneRuleModal from "./NotionDoneRuleModal.svelte";

/** A Notion page's (or database's) details, as linked to a ticket. */
type NotionLinkPopoverProps = {
  /** A Notion link of a ticket. */
  link: TicketLink;
  /** What opens it: its chip. */
  trigger: Snippet<[PopoverTriggerAttributes]>;
};
const { link, trigger }: NotionLinkPopoverProps = $props();

let open = $state(false);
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
      · {link.label}
    {/if}
  {/if}
{/snippet}

{#snippet copyId()}
  <CopyButton value={link.label} class="-ml-1.5" />
{/snippet}

{#snippet extras()}
  {#if page}
    {#each page.tags as tag (tag.name)}
      <Inline as="span" gap="xs">
        <NotionColorDot color={tag.color} />
        <Text as="span" size="small">{tag.name}</Text>
      </Inline>
    {/each}
  {/if}
{/snippet}

{#snippet fetchErrorNotice()}
  Notion doesn't let this workspace's token see it: it may be someone else's
  private page, in another Notion workspace than the token's, or deleted for
  good.
{/snippet}

{#snippet doneWhen()}
  {rule ? describeRule(rule) : DEFAULT_RULE}
  {#if rule?.ofChantiers}
    <Text as="span" level="muted">· from the setup of its database</Text>
  {:else}
    <Button
      variant="ghost"
      size="xs"
      class="-my-0.5"
      onclick={() => {
        // Closed first: the modal isn't within it
        open = false;
        showRule = true;
      }}
    >
      Change…
    </Button>
  {/if}
{/snippet}

{#snippet details()}
  <DescriptionList
    divided
    labelWidth="sm"
    items={[
      ...(snapshot?.inTrash
        ? [
            {
              label: "Trash",
              value: `It's in Notion's trash: restore it there${link.fromNotion ? "." : ", or remove the link."}`,
            },
          ]
        : []),
      ...(page && page.assignees.length > 0
        ? [
            {
              label: page.assignees.length > 1 ? "Assignees" : "Assignee",
              value: page.assignees.join(", "),
            },
          ]
        : []),
      ...(page?.due ? [{ label: "Due", value: formatDue(page.due) }] : []),
      ...(database ? [{ label: "Done when", value: doneWhen }] : []),
      ...(snapshot
        ? [
            {
              label: "Updated",
              value: formatRelativeTime(snapshot.lastEditedAt),
            },
          ]
        : []),
    ]}
  />
{/snippet}

<LinkPopover
  bind:open
  {link}
  provider="notion"
  {trigger}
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
