<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import {
  type NotionTickets,
  notionDatabaseQueryOptions,
} from "#domains/planning";
import { teamQueryOptions } from "#domains/team";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ButtonGroup from "#shared/ui/molecules/ButtonGroup.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { createSetTicketSetupMutation } from "../api/mutations";
import TicketSetupForm from "./TicketSetupForm.svelte";

/**
 * Picks the database of the tickets and its columns. Once there's one, saves the changes right away: the first one is only
 * saved with the first synchronization.
 */
type TicketSetupProps = {
  onDone: (setup: NotionTickets) => void;
  onCancel: () => void;
};
const { onDone, onCancel }: TicketSetupProps = $props();

const formId = $props.id();
const chantiersSetup = createQuery(() => notionDatabaseQueryOptions);
const current = $derived(chantiersSetup.data?.tickets);
const team = createQuery(() => teamQueryOptions);
let picked = $state<NotionTickets | null>(null);
const save = createSetTicketSetupMutation();

const submit = async () => {
  if (!picked || save.isPending) return;
  const setup = $state.snapshot(picked);
  if (!current) {
    onDone(setup);
    return;
  }
  // Its failure is shown from the mutation
  await save.mutateAsync(setup).then(
    () => onDone(setup),
    () => {},
  );
};
</script>

<!-- Its padding is for the focus indicators -->
<ScrollArea contained padding="xs" class="-mx-1 flex-1">
  <Stack gap="lg">
    <TicketSetupForm
      id={formId}
      onPicked={(setup) => (picked = setup)}
      onSubmit={submit}
    />
    {#if current && picked && picked.dataSourceId !== current.dataSourceId}
      <InlineMessage tone="warning">
        The tickets of {current.title || "the current database"} won't follow
        Notion anymore: those that nobody used go away.
      </InlineMessage>
    {/if}
  </Stack>
</ScrollArea>
{#if save.isError}
  <ErrorBanner
    title="Could not save the setup"
    error={save.error}
    onDismiss={() => save.reset()}
  />
{/if}
{#if team.data && picked}
  <Text size="small" level="muted">
    Your team {team.data.name} gets the same setup with your next push.
  </Text>
{/if}
<ButtonGroup align="end" class="shrink-0">
  <Button variant="ghost" disabled={save.isPending} onclick={onCancel}>
    Cancel
  </Button>
  <Button
    type="submit"
    form={formId}
    disabled={!picked}
    pending={save.isPending}
  >
    {current ? "Save" : "Continue"}
  </Button>
</ButtonGroup>
