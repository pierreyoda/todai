<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import Heading from "#shared/ui/atoms/Heading.svelte";
import Pressable from "#shared/ui/atoms/Pressable.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import List from "#shared/ui/organisms/List.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { createResolveConflictMutation } from "../api/mutations";
import { teamConflictsQueryOptions } from "../api/queries";
import { describeConflict, describeSide, sideOwners } from "../model/conflicts";
import type { Side, TeamConflict } from "../model/types";
import { syncWindows } from "../state/syncWindows.svelte";
import { createTeamMembers } from "../state/teamMembers.svelte";

/** What both the user and their team changed, to pick a value of: closing it leaves the rest for later. */
type ConflictsModalProps = {
  show: boolean;
};
let { show = $bindable() }: ConflictsModalProps = $props();

const members = createTeamMembers();
const conflicts = createQuery(() => teamConflictsQueryOptions);
const resolve = createResolveConflictMutation();
const isResolved = $derived(conflicts.data?.length === 0);
</script>

{#snippet choice(conflict: TeamConflict, side: Side, whose: string)}
  {@const value = describeSide(conflict, side, members.nameOf)}
  <Pressable
    shape="card"
    disabled={resolve.isPending}
    onclick={() => resolve.mutate({ conflict, side })}
  >
    <Stack gap="xs">
      <Text size="small" level="muted" weight="medium">{whose}</Text>
      <!-- Whole, even a long description: the difference may be at its end -->
      <Text level={value === null ? "muted" : "strong"} preserve>{value ?? "None"}</Text>
    </Stack>
  </Pressable>
{/snippet}

<Modal
  title="Conflicts"
  bind:show size={isResolved ? "md" : "lg"}>
  {#if conflicts.isError}
    <ErrorBanner title="Could not load the conflicts" error={conflicts.error} />
  {:else if !conflicts.data}
    <LoadingState size="sm" label="Loading the conflicts…" />
  {:else if isResolved}
    <Text role="status">
      No conflicts left. Push to share what you kept with your team.
    </Text>
  {:else}
    <Text>
      You and your team changed the same things. Pick what to keep: until then,
      this workspace has your values, and nothing can be pushed.
    </Text>
    {#if resolve.isError}
      <ErrorBanner
        title="Could not resolve this conflict"
        error={resolve.error}
        onDismiss={() => resolve.reset()}
      />
    {/if}
    <!-- The padding is for the outlines, which would be cut -->
    <ScrollArea padding="xs" contained class="-m-1 flex-1">
      <List gap="xl">
        {#each conflicts.data as conflict (`${conflict.path} ${conflict.field}`)}
          {@const author =
            conflict.teamAuthor && members.nameOf(conflict.teamAuthor)}
          {@const { name, detail } = describeConflict(conflict)}
          {@const owners = sideOwners(conflict, author)}
          <Stack as="li">
            <Inline justify="between" align="baseline" gap="lg">
              <Heading level={3} truncate title={name}>{name}</Heading>
              <Text as="span" size="small" level="muted" class="shrink-0">
                {detail}
              </Text>
            </Inline>
            <div class="grid grid-cols-2 gap-2">
              {@render choice(conflict, "local", owners.local)}
              {@render choice(conflict, "team", owners.team)}
            </div>
          </Stack>
        {/each}
      </List>
    </ScrollArea>
  {/if}
  {#snippet actions()}
    <Button variant="ghost" onclick={() => (show = false)}>
      {isResolved ? "Close" : "Later"}
    </Button>
    {#if isResolved}
      <Button onclick={() => syncWindows.open("push")}>Push…</Button>
    {/if}
  {/snippet}
</Modal>
