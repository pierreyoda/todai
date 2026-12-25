<script lang="ts">
import type { ComponentProps } from "svelte";
import type { ClassValue } from "svelte/elements";
import Button from "#shared/ui/atoms/Button.svelte";
import Divider from "#shared/ui/atoms/Divider.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import FieldSwitch from "#shared/ui/molecules/FieldSwitch.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import StatusLine from "#shared/ui/molecules/StatusLine.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { resolve } from "$app/paths";
import { createRestoreSyncedTicketsMutation } from "../api/mutations";
import {
  countTickets,
  describeContinued,
  describeLeft,
  describeObstacle,
  describeUnavailable,
  SPRINT_OVER,
} from "../model/messages";
import { describeTeams } from "../model/teams";
import type { SyncedGroup, SyncScope } from "../model/types";
import { ticketDepartures } from "../state/departures.svelte";
import { createTicketSync } from "../state/ticketSync.svelte";
import TicketSetupModal from "./TicketSetupModal.svelte";
import TicketSyncStartModal from "./TicketSyncStartModal.svelte";
import TicketSyncStopModal from "./TicketSyncStopModal.svelte";

/**
 * Syncs the tickets of a chantier or of a sprint with Notion, if it's linked to its page: starts and stops it, keeps them
 * up to date while it's shown, and tells where this stands.
 */
type TicketSyncSwitchProps = {
  kind: SyncScope["kind"];
  /** The chantier, or the sprint. */
  group: SyncedGroup;
  class?: ClassValue;
};
const { kind, group, class: extraClass }: TicketSyncSwitchProps = $props();

const scope = $derived({ kind, id: group.id });

const live = createTicketSync(
  () => scope,
  () => group,
);
const restore = createRestoreSyncedTicketsMutation(() => scope);

const left = $derived(describeLeft(ticketDepartures.of(group.id), kind));

let starting = $state(false);
let pickingTeams = $state(false);
let stopping = $state(false);
let settingUp = $state(false);

/** Where it stands, next to the switch. */
const standing = $derived.by(
  (): Pick<
    ComponentProps<typeof StatusLine>,
    "items" | "updatedAt" | "updatedLabel"
  > => {
    if (!live.isOn)
      return {
        items: [
          kind === "sprint"
            ? "The tickets of the teams you pick, kept up to date"
            : "All its tickets in Notion, kept up to date",
        ],
      };
    if (!live.isNotionConnected)
      return { items: ["Connect Notion to keep them up to date"] };
    if (live.isRefreshing) return { items: ["Checking…"] };
    const updatedAt = live.checkedAt ?? undefined;
    if (live.problem)
      return {
        items: [{ text: live.problem.text, tone: "warning" }],
        updatedAt,
        updatedLabel: "last checked",
      };
    if (live.status?.isOver) return { items: [SPRINT_OVER] };
    return { items: [], updatedAt, updatedLabel: "Checked" };
  },
);

type Line = {
  id: string;
  text: string;
  /** After the text. */
  link?: { label: string; href: string };
  isProblem?: boolean;
  action?: { label: string; onclick: () => void; disabled?: boolean };
};
/** What there is to know about its tickets, and what to do about it. */
const lines = $derived.by((): Line[] => {
  const sync = live.status;
  if (!sync || !live.isOn) return [];
  const found: Line[] = [];
  if (kind === "sprint")
    found.push({
      id: "teams",
      text: describeTeams(sync.teams),
      action: live.isNotionConnected
        ? { label: "Teams…", onclick: () => (pickingTeams = true) }
        : undefined,
    });
  if (live.obstacle)
    found.push({
      id: "obstacle",
      text: describeObstacle(live.obstacle),
      isProblem: true,
      action:
        live.obstacle.kind === "missingColumns"
          ? { label: "Choose", onclick: () => (settingUp = true) }
          : undefined,
    });
  if (left)
    found.push({
      id: "left",
      text: left,
      action: {
        label: "Got it",
        onclick: () => ticketDepartures.close(group.id),
      },
    });
  if (sync.continued > 0)
    found.push({ id: "continued", text: describeContinued(sync.continued) });
  if (sync.unavailable > 0)
    found.push({
      id: "unavailable",
      text: describeUnavailable(sync.unavailable),
    });
  for (const { chantierId, name, count } of sync.elsewhere)
    found.push({
      id: chantierId,
      text: `${countTickets(count)} ${count === 1 ? "is" : "are"} in another chantier:`,
      link: {
        label: name,
        href: resolve("/(workspace)/chantiers/[id]", { id: chantierId }),
      },
    });
  if (sync.deleted > 0)
    found.push({
      id: "deleted",
      text: `You deleted ${countTickets(sync.deleted)} of this ${kind}`,
      action: {
        label: "Restore",
        onclick: () => restore.mutate(),
        disabled: restore.isPending,
      },
    });
  return found;
});
</script>

{#if group.notion && live.status && (live.isOn || live.canStart)}
  <Card
    as="section"
    padding="none"
    gap="none"
    class={["shrink-0", extraClass]}
    aria-label="Tickets from Notion"
  >
    <!-- As tall with or without a button -->
    <Inline gap="md" class="mr-2 ml-3 min-h-10">
      <FieldSwitch
        label="Sync the tickets from Notion"
        checked={live.isOn}
        onToggle={(on) => {
          if (on) starting = true;
          else stopping = true;
        }}
      />
      <StatusLine {...standing} size="md" role="status" class="flex-1" />
      {#if live.isOn}
        {#if !live.isNotionConnected || (live.problem?.fix === "integrations" && !live.isRefreshing)}
          <Button
            variant="ghost"
            size="sm"
            href={resolve("/settings/integrations")}
          >
            Open Integrations
          </Button>
        {:else}
          <Button
            variant="ghost"
            size="sm"
            icon={IconArrowPath}
            pending={live.isRefreshing}
            onclick={live.refresh}
          >
            {live.problem && !live.isRefreshing ? "Try again" : "Refresh"}
          </Button>
        {/if}
      {/if}
    </Inline>
    {#if lines.length > 0}
      <Divider strength="subtle" />
      <List items={lines} divided>
        {#snippet item({ text, link, isProblem, action })}
          {#snippet title()}
            <Text
              as="span"
              tone={isProblem ? "warning" : undefined}
              role={isProblem ? "alert" : undefined}
            >
              {text}
              {#if link}<Link href={link.href}>{link.label}</Link>{/if}
            </Text>
          {/snippet}
          {#snippet actions()}
            <Button
              variant={isProblem ? "secondary" : "ghost"}
              size="sm"
              disabled={action?.disabled}
              onclick={action?.onclick}
            >
              {action?.label}
            </Button>
          {/snippet}
          <ListItem
            {title}
            actions={action ? actions : undefined}
            showActions
            truncate={false}
          />
        {/snippet}
      </List>
    {/if}
  </Card>
{/if}
{#if starting}
  <TicketSyncStartModal bind:show={starting} {scope} name={group.name} />
{/if}
{#if pickingTeams}
  <TicketSyncStartModal
    bind:show={pickingTeams}
    {scope}
    name={group.name}
    isSynced
  />
{/if}
{#if stopping}
  <TicketSyncStopModal bind:show={stopping} {scope} />
{/if}
{#if settingUp}
  <TicketSetupModal bind:show={settingUp} />
{/if}
