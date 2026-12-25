<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import { createDeleteNotionDoneRuleMutation } from "../api/mutations";
import { notionDoneRulesQueryOptions } from "../api/queries";
import { DEFAULT_RULE, describeRule } from "../model/rules";
import type { NotionDoneRule } from "../model/types";
import NotionDoneRuleModal from "./NotionDoneRuleModal.svelte";

/** The done rules of the active workspace's Notion databases, to edit or reset: in the integrations settings. */
const rules = createQuery(() => notionDoneRulesQueryOptions);
const reset = createDeleteNotionDoneRuleMutation();

let editing = $state<NotionDoneRule | null>(null);
let showModal = $state(false);
const edit = (rule: NotionDoneRule) => {
  editing = rule;
  showModal = true;
};
</script>

<Section title="When pages are done" level={4} size="control" divided>
  {#if rules.isError}
    <ErrorBanner title="Could not list the done rules" error={rules.error} />
  {:else if rules.data && rules.data.length > 0}
    <List items={rules.data} itemKey={(rule) => rule.dataSourceId} gap="xs">
      {#snippet item(rule)}
        <Inline as="li" gap="sm">
          <Text as="span" class="flex-1">
            <Text as="span" level="strong" weight="medium">
              {rule.databaseTitle}</Text
            >: done when {describeRule(rule)}
          </Text>
          {#if rule.ofChantiers}
            <Text as="span" size="small" level="muted">From its setup</Text>
          {:else}
            <Button variant="secondary" size="xs" onclick={() => edit(rule)}>
              Edit…
            </Button>
            <Button
              variant="ghost"
              size="xs"
              disabled={reset.isPending}
              onclick={() => reset.mutate(rule.dataSourceId)}
            >
              Reset
            </Button>
          {/if}
        </Inline>
      {/snippet}
    </List>
    <Text size="small" level="muted">
      Other databases' pages are done once their Status is in its Complete
      group.
    </Text>
  {:else if rules.data}
    <Text size="small" level="muted">
      A page is done once {DEFAULT_RULE}. To use another column of a database
      (e.g. a Stage select), click one of its pages' links, then Change… next to
      “Done when”.
    </Text>
  {/if}
  {#if reset.isError}
    <ErrorBanner
      title="Could not reset the rule"
      error={reset.error}
      onDismiss={() => reset.reset()}
    />
  {/if}
</Section>
{#if editing}
  <NotionDoneRuleModal
    bind:show={showModal}
    dataSourceId={editing.dataSourceId}
    databaseTitle={editing.databaseTitle}
  />
{/if}
