<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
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

const onsubmit = (event: SubmitEvent) => {
  event.preventDefault();
  if (!url.trim() || link.isPending) return;
  link.mutate({ id: chantier.id, url: url.trim() });
};
</script>

<!-- Only the pages of the workspace's database can be linked -->
{#if chantier.notion || setup.data}
  <section class="notion">
    {#if chantier.notion}
      <ConfirmButton
        variant="secondary"
        disabled={link.isPending}
        onclick={() => link.mutate({ id: chantier.id, url: null })}
      >
        Remove the link to Notion
      </ConfirmButton>
      <p class="hint">
        It keeps its name, its notes and its tickets, and isn't updated from
        Notion anymore.
      </p>
    {:else if linking}
      <form class="form" {onsubmit}>
        <FieldText
          bind:value={url}
          label="Address of its page in {setup.data?.database.title || 'Notion'}"
          placeholder="https://www.notion.so/…"
          autocomplete="off"
        />
        <Button type="submit" disabled={!url.trim() || link.isPending}>
          {link.isPending ? "Linking…" : "Link"}
        </Button>
      </form>
      <p class="hint">Its name then comes from Notion. Its notes are kept.</p>
    {:else}
      <Button variant="secondary" onclick={() => (linking = true)}>
        Link to a Notion page
      </Button>
    {/if}
    {#if link.error}
      <ErrorBanner
        title={chantier.notion ? "Could not remove the link" : "Could not link this page"}
        error={link.error}
      />
    {/if}
  </section>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .notion {
    @apply mt-4 flex flex-col gap-2 border-t border-white/10 pt-4;
  }

  .form {
    @apply flex flex-col gap-3;
  }

  .hint {
    @apply text-center text-xs/5 text-slate-400;
  }
</style>
