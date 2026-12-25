<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";

import { PROVIDERS, type Provider } from "#core/integrations";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import IconLink from "#shared/ui/icons/IconLink.svelte";
import Banner from "#shared/ui/organisms/Banner.svelte";
import type { Ticket } from "../../model/types";
import { linkProvider } from "../model/links";

type ConnectIntegrationTipProps = {
  /** The tickets shown: the tip is for the providers of their links, while the workspace isn't connected to them. */
  tickets: readonly Ticket[];
};
const { tickets }: ConnectIntegrationTipProps = $props();

/** What the tip tells for each provider. */
const TIPS: Record<Provider, { title: string; detail: string }> = {
  github: {
    title: "See checks, reviews and states on your links",
    detail:
      "Links work as they are: they open in your browser. Connect GitHub to this workspace and they also show where each pull request and issue stands.",
  },
  notion: {
    title: "See where your Notion pages stand",
    detail:
      "Links work as they are: they open in your browser. Connect Notion to this workspace and they also show each page's status, assignees and due date.",
  },
};

const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const workspace = $derived(activeWorkspace.data);

/** Dismissed once per workspace and provider, on this machine only. */
const storageKey = (provider: Provider, workspaceId: string) =>
  `todai:connect-${provider}-tip-dismissed:${workspaceId}`;
const readDismissed = (provider: Provider, workspaceId: string) => {
  try {
    return localStorage.getItem(storageKey(provider, workspaceId)) === "1";
  } catch {
    return false;
  }
};
/** The keys it was dismissed under since the page was opened. */
let dismissedNow = $state<string[]>([]);
const dismissed = (provider: Provider) =>
  !workspace ||
  dismissedNow.includes(storageKey(provider, workspace.id)) ||
  readDismissed(provider, workspace.id);

/** The first provider whose links are shown while the workspace isn't connected to it, unless dismissed for it. */
const shown = $derived(
  PROVIDERS.find(
    (provider) =>
      !!workspace &&
      !isConnected(workspace, provider) &&
      !dismissed(provider) &&
      tickets.some((ticket) =>
        ticket.links.some((link) => linkProvider(link) === provider),
      ),
  ),
);

const dismiss = (provider: Provider) => {
  if (!workspace) return;
  const key = storageKey(provider, workspace.id);
  dismissedNow = [...dismissedNow, key];
  try {
    localStorage.setItem(key, "1");
  } catch {
    // Only for this time, then
  }
};
</script>

{#if shown}
  {@const tip = TIPS[shown]}
  <Banner
    icon={IconLink}
    title={tip.title}
    detail={tip.detail}
    stacked
    label="Tip"
    class="mx-2 mt-2"
    onDismiss={() => dismiss(shown)}
  >
    {#snippet actions()}
      <Button variant="secondary" size="sm" href="/settings/integrations">
        Open Integrations
      </Button>
    {/snippet}
  </Banner>
{/if}
