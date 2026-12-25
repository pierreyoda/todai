<script lang="ts">
import Text from "#shared/ui/atoms/Text.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import { changeName, countOf, describeChange } from "../model/changes";
import type { PreviewedChange } from "../model/types";

/** Changes that have the same state, under a title: nothing without any. */
type PushedChangesProps = {
  title: string;
  changes: readonly PreviewedChange[];
};
const { title, changes }: PushedChangesProps = $props();

/** A first push can have thousands. */
const MAX_SHOWN = 100;
</script>

{#if changes.length > 0}
  <Section {title} level={3} count={changes.length.toLocaleString("en-US")}>
    <Card padding="xs">
      <ScrollArea class="max-h-48" label={title}>
        <List>
          {#each changes.slice(0, MAX_SHOWN) as change (change.path)}
            <ListItem
              size="sm"
              title={changeName(change)}
              trailing={describeChange(change)}
            />
          {/each}
          {#if changes.length > MAX_SHOWN}
            <ListItem size="sm">
              {#snippet title()}
                <Text as="span" size="small" level="muted">
                  And {countOf(changes.length - MAX_SHOWN, "other")}
                </Text>
              {/snippet}
            </ListItem>
          {/if}
        </List>
      </ScrollArea>
    </Card>
  </Section>
{/if}
