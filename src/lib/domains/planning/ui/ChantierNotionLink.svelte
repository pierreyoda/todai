<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Form from "#shared/ui/organisms/Form.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import { createLinkChantierMutation } from "../api/mutations";
import { notionDatabaseQueryOptions } from "../api/queries";
import type { Chantier } from "../model/types";

/** Links a chantier to its page in Notion, by address, or removes this link. */
type ChantierNotionLinkProps = {
  chantier: Chantier;
  onDone: () => void;
};
const { chantier, onDone }: ChantierNotionLinkProps = $props();

const setup = createQuery(() => notionDatabaseQueryOptions);
const link = createLinkChantierMutation({ onSuccess: () => onDone() });
let linking = $state(false);
let url = $state("");

const submit = () => {
  if (url.trim()) link.mutate({ id: chantier.id, url: url.trim() });
};
</script>

<!-- Only the pages of the workspace's database can be linked -->
{#if chantier.notion || setup.data}
  <Section aria-label="Its page in Notion" divided>
    {#if chantier.notion}
      <Inline>
        <ConfirmButton
          variant="secondary"
          disabled={link.isPending}
          onclick={() => link.mutate({ id: chantier.id, url: null })}
        >
          Remove the link to Notion
        </ConfirmButton>
      </Inline>
      <Text size="small" level="muted">
        It keeps its name, its notes and its tickets, and isn't updated from
        Notion anymore.
      </Text>
    {:else if linking}
      <Form onSubmit={submit} pending={link.isPending} gap="md">
        <FieldText
          bind:value={url}
          label="Address of its page in {setup.data?.database.title || 'Notion'}"
          hint="Its name then comes from Notion. Its notes are kept."
          placeholder="https://www.notion.so/…"
          autocomplete="off"
        />
        {#snippet actions()}
          <Button
            type="submit"
            variant="secondary"
            disabled={!url.trim()}
            pending={link.isPending}
          >
            Link
          </Button>
        {/snippet}
      </Form>
    {:else}
      <Inline>
        <Button variant="secondary" onclick={() => (linking = true)}>
          Link to a Notion page
        </Button>
      </Inline>
    {/if}
    {#if link.error}
      <ErrorBanner
        title={chantier.notion ? "Could not remove the link" : "Could not link this page"}
        error={link.error}
      />
    {/if}
  </Section>
{/if}
