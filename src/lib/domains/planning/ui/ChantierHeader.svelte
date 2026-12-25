<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import { MarkdownContent } from "#core/markdown";
import { dateToTodaiDate } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconArrowTopRightOnSquare from "#shared/ui/icons/IconArrowTopRightOnSquare.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import PageHeader from "#shared/ui/wrappers/PageHeader.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import { formatDateTime } from "#shared/utils/timestamps.ts";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import { createToggleChantierMutation } from "../api/mutations";
import {
  chantiersRefreshQueryOptions,
  notionDatabaseQueryOptions,
} from "../api/queries";
import { isLate } from "../model/chantiers";
import { pageValues } from "../model/notionPages";
import type { Chantier, ProgressSpot } from "../model/types";
import type { LitShares } from "../model/weights";
import ChantierNotices from "./ChantierNotices.svelte";
import ChantierUpsertModal from "./ChantierUpsertModal.svelte";
import PageValues from "./PageValues.svelte";
import ProgressDonut from "./ProgressDonut.svelte";
import ProgressLegend from "./ProgressLegend.svelte";

type ChantierHeaderProps = {
  chantier: Chantier;
  /** Opens its page in Notion. */
  onOpen: (url: string) => void;
  /** After its own buttons, e.g. how to show its tickets. */
  actions?: Snippet;
  /** The ticket to light up in its progress, if any. */
  spot?: ProgressSpot;
  /** What stays bright of its progress, if only some of its tickets are shown. */
  lit?: LitShares;
  /** After its progress, e.g. the one of some of its tickets. */
  progress?: Snippet;
};
const {
  chantier,
  onOpen,
  actions: pageActions,
  spot,
  lit,
  progress,
}: ChantierHeaderProps = $props();

const setup = createQuery(() => notionDatabaseQueryOptions);
// Kept up to date while it's shown
createQuery(() => ({
  ...chantiersRefreshQueryOptions,
  enabled: !!chantier.notion,
}));
const values = $derived(
  chantier.notion?.page && setup.data
    ? pageValues(
        chantier.notion.page,
        setup.data,
        isLate(chantier, dateToTodaiDate(new Date())),
      )
    : [],
);

const toggle = createToggleChantierMutation();
const completed = $derived(!!chantier.completedAt);
let editing = $state(false);
/** The part of its progress that's highlighted, if any. */
let activePart = $state<string>();
const onDeleted = () => goto(resolve("/(workspace)/chantiers"));
</script>

<PageHeader title={chantier.name} divided>
  {#snippet aside()}
    <ProgressDonut
      progress={chantier}
      color={chantier.color}
      bind:active={activePart}
      {spot}
      {lit}
    />
  {/snippet}
  {#snippet actions()}
    {#if chantier.notion}
      {@const { url } = chantier.notion}
      <Button
        variant="secondary"
        size="sm"
        icon={IconArrowTopRightOnSquare}
        onclick={() => onOpen(url)}
      >
        Open in Notion
      </Button>
    {:else}
      <Button
        variant="secondary"
        size="sm"
        disabled={toggle.isPending}
        onclick={() =>
          toggle.mutate({ id: chantier.id, completed: !completed })}
      >
        {completed ? "Reopen" : "Complete"}
      </Button>
    {/if}
    <Button variant="secondary" size="sm" onclick={() => (editing = true)}>
      Edit
    </Button>
    {@render pageActions?.()}
  {/snippet}
  {#snippet details()}
    {#if chantier.completedAt}
      <Text as="span" tabular>
        Completed: {formatDateTime(chantier.completedAt)}
      </Text>
    {/if}
    <ProgressLegend
      progress={chantier}
      color={chantier.color}
      bind:active={
        () => activePart ?? spot?.state, (part) => (activePart = part)
      }
    />
    {@render progress?.()}
    {#if values.length > 0}
      <div class="w-full"><PageValues {values} /></div>
    {/if}
  {/snippet}
  <ChantierNotices {chantier} {onDeleted} />
  {#if toggle.error}
    <ErrorBanner title="Could not change the chantier" error={toggle.error} />
  {/if}
  {#if chantier.description}
    <!-- Scrolls on its own, so that the tickets stay in view -->
    <ScrollArea label="Description" class="max-h-40 max-w-prose">
      <MarkdownContent content={chantier.description} />
    </ScrollArea>
  {/if}
</PageHeader>
{#if editing}
  <ChantierUpsertModal
    bind:show={editing}
    existing={chantier}
    {onDeleted}
  />
{/if}
