<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import Heading from "#shared/ui/atoms/Heading.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import Form from "#shared/ui/organisms/Form.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import type { Ticket } from "../../model/types";
import {
  createAddTicketLinksMutation,
  createRemoveTicketLinkMutation,
} from "../api/mutations";
import { openLink } from "../api/openLink";
import { formatLinksCount, linkItemName, linkKindName } from "../model/links";
import type { TicketLink } from "../model/types";
import LinkKindIcon from "./LinkKindIcon.svelte";

/**
 * The links of a ticket, added and removed right away: unlike its other fields, they're not submitted. As tall however
 * many there are, scrolling past a few of them.
 */
type TicketLinksEditorProps = {
  ticket: Ticket;
};
const { ticket }: TicketLinksEditorProps = $props();

const titleId = $props.id();
let url = $state("");
const addLink = createAddTicketLinksMutation(() => ticket);
const removeLink = createRemoveTicketLinkMutation();

const add = () => {
  if (!url.trim()) return;
  addLink.mutate([url], { onSuccess: () => (url = "") });
};

const detailOf = (link: TicketLink) => {
  if (link.github)
    return `${linkKindName(link.kind)} · ${link.github.owner}/${link.github.repo}`;
  return link.notion ? linkItemName(link) : link.url;
};
</script>

<Stack as="section" gap="sm" aria-labelledby={titleId}>
  <!-- The title on the left, the field adding a link on the right -->
  <Inline gap="lg">
    <Inline gap="sm" align="baseline" class="shrink-0">
      <Heading level={3} size="control" id={titleId}>Links</Heading>
      {#if ticket.links.length > 0}
        <Text as="span" size="small" level="muted" tabular>
          {formatLinksCount(ticket.links.length)}
        </Text>
      {/if}
    </Inline>
    <!-- A form of its own, so that Enter adds the link rather than submitting the ticket -->
    <Form onSubmit={add} pending={addLink.isPending} class="flex-1">
      <Inline gap="sm">
        <FieldText
          label="Link to add"
          hideLabel
          placeholder="Paste a pull request, an issue, a Notion page or any link"
          autocomplete="off"
          spellcheck={false}
          bind:value={url}
          class="flex-1"
        />
        <Button
          type="submit"
          variant="secondary"
          disabled={!url.trim()}
          pending={addLink.isPending}
        >
          Add
        </Button>
      </Inline>
    </Form>
  </Inline>
  <Card padding="none">
    {#if ticket.links.length > 0}
      <ScrollArea fade contained class="h-48">
        <List items={ticket.links} label="Links" divided>
          {#snippet item(link)}
            {#snippet kind()}
              <LinkKindIcon kind={link.kind} />
            {/snippet}
            {#snippet fromNotion()}
              <Text
                as="span"
                size="small"
                level="muted"
                title="Removed from here once it's removed there"
              >
                From Notion
              </Text>
            {/snippet}
            {#snippet remove()}
              <IconButton
                icon={IconXMark}
                label={`Remove the link to ${link.label}`}
                disabled={removeLink.isPending}
                onclick={() => removeLink.mutate(link)}
              />
            {/snippet}
            <ListItem
              size="sm"
              leading={kind}
              title={link.label}
              tooltip={`${link.url}: opens in your browser`}
              detail={detailOf(link)}
              inline
              href={link.url}
              onclick={(event) => {
                event.preventDefault();
                openLink(link.url);
              }}
              trailing={link.fromNotion ? fromNotion : undefined}
              actions={link.fromNotion ? undefined : remove}
              showActions
            />
          {/snippet}
        </List>
      </ScrollArea>
    {:else}
      <div class="grid h-48 place-items-center">
        <Text level="muted">No links yet</Text>
      </div>
    {/if}
  </Card>
  {#if addLink.isError}
    <InlineMessage tone="danger" variant="plain">
      {String(addLink.error)}
    </InlineMessage>
  {/if}
  {#if removeLink.isError}
    <InlineMessage tone="danger" variant="plain">
      {String(removeLink.error)}
    </InlineMessage>
  {/if}
</Stack>
