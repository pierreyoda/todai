<script lang="ts">
import type { Snippet } from "svelte";
import { PersonAvatar } from "#domains/people";
import Avatar from "#shared/ui/atoms/Avatar.svelte";
import Badge from "#shared/ui/atoms/Badge.svelte";
import KanbanColumn from "#shared/ui/organisms/KanbanColumn.svelte";
import type { RecapColumn } from "../model/types";
import { plural } from "../model/words";
import StatusBar from "./StatusBar.svelte";

/** What someone has in the sprint: who they are and how far they are, then `children`. */
type RecapColumnProps = {
  column: RecapColumn;
  /** In how many chantiers they have tickets. */
  chantierCount: number;
  /** What to say rather than `children`, if there's nothing to show. */
  emptyText: string | null;
  children: Snippet;
};
const { column, chantierCount, emptyText, children }: RecapColumnProps =
  $props();

const { person, counts, progress } = $derived(column);
const summary = $derived(
  [
    chantierCount > 0 && plural(chantierCount, "chantier"),
    counts.inProgress > 0
      ? `${counts.inProgress} in progress`
      : progress.count > 0 && plural(progress.count, "ticket"),
    // The bar tells it otherwise: there is little room
    progress.count === 0 &&
      counts.cancelled > 0 &&
      `${counts.cancelled} cancelled`,
  ]
    .filter(Boolean)
    .join(" · "),
);
</script>

{#snippet you()}
  <Badge variant="plain" size="sm">You</Badge>
{/snippet}

<KanbanColumn
  data-person-id={person?.id}
  title={person?.name ?? "Nobody"}
  marks={person?.isMe ? you : undefined}
  subtitle={summary || "No tickets"}
  stickyHeader
  empty={emptyText !== null}
  hint={emptyText ?? undefined}
>
  {#snippet leading()}
    {#if person}
      <PersonAvatar {person} size="md" />
    {:else}
      <Avatar name={null} size="md" />
    {/if}
  {/snippet}
  {#snippet header()}
    <StatusBar {progress} />
  {/snippet}
  {@render children()}
</KanbanColumn>
