<script lang="ts">
import type { UUID } from "node:crypto";
import { createQuery } from "@tanstack/svelte-query";
import { untrack } from "svelte";
import {
  createTeamMembers,
  pushPreviewQueryOptions,
  teamQueryOptions,
} from "#domains/team";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import SettingsGroup from "#shared/ui/wrappers/SettingsGroup.svelte";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import { page } from "$app/state";
import { createChangePeopleMutation } from "../api/mutations";
import {
  peopleTicketsQueryOptions,
  teamPeopleQueryOptions,
  ticketPeopleQueryOptions,
} from "../api/queries";
import type { TeamChantier } from "../model/constellation";
import { isSelectionToPush } from "../model/selection";
import type { TeamPerson } from "../model/types";
import { describeLinks } from "../model/words";
import { workByPerson } from "../model/work";
import { refusedSuggestions } from "../state/refusedSuggestions";
import PeopleList from "./PeopleList.svelte";
import PeopleToAdd from "./PeopleToAdd.svelte";
import TeamConstellation from "./TeamConstellation.svelte";

/** Picks the people of the team, among those who have tickets in Notion: for the sprints, the chantiers and the recap. */
type PeopleSettingsProps = {
  /** The one that Team Recap opens on: `null` without any. */
  sprint: { id: UUID; name: string } | null;
  chantiers: readonly TeamChantier[];
};
const { sprint, chantiers }: PeopleSettingsProps = $props();

const team = createQuery(() => teamQueryOptions);
const members = createTeamMembers();
const picked = createQuery(() => ({
  ...teamPeopleQueryOptions(team.data?.login ?? null),
  enabled: team.data !== undefined,
}));
const everyone = createQuery(() =>
  ticketPeopleQueryOptions(sprint?.id ?? null),
);
const tickets = createQuery(() =>
  peopleTicketsQueryOptions(sprint?.id ?? null),
);
const change = createChangePeopleMutation();

/** What a push would publish: nobody's name before one. */
const preview = createQuery(() => ({
  ...pushPreviewQueryOptions,
  enabled: !!team.data,
}));
const isToPush = $derived(isSelectionToPush(preview.data ?? []));

const people = $derived(picked.data?.people ?? []);
const suggestions = $derived(
  (picked.data?.suggestions ?? []).filter((it) => !refusedSuggestions.has(it)),
);
const shownChantiers = $derived(
  new Set(chantiers.flatMap((it) => (it.isDismissed ? [] : it.id))),
);
const works = $derived(
  workByPerson(tickets.data ?? [], people, !!team.data, shownChantiers),
);
/** Each one read, whatever the others are: a query only tells the changes of what was read of it. */
const isLoaded = $derived(
  [picked.data, everyone.data, tickets.data].every((it) => it !== undefined),
);
const error = $derived(picked.error ?? everyone.error ?? tickets.error);

/** Who is pointed, in the drawing or in the list. */
let active = $state<string>();
let pinned = $state<string>();

/** Led there from the pages that show these people: once it's as tall as it will be. */
let section = $state<HTMLElement>();
$effect(() => {
  if (isLoaded && page.url.hash === "#people")
    untrack(() => section?.scrollIntoView());
});

const pickMember = (person: TeamPerson, login: string | null) => {
  const { id: personId, githubLogin } = person;
  if (login === null) {
    // Not to be suggested again right after
    const theirs = suggestions.filter((it) => it.personId === personId);
    for (const suggestion of theirs) refusedSuggestions.add(suggestion);
    if (githubLogin === null) return;
    refusedSuggestions.add({ personId, login: githubLogin });
  }
  if (login !== githubLogin)
    change.mutate({ kind: "member", id: personId, login });
};
</script>

{#snippet openRecap()}
  <Button
    variant="secondary"
    size="sm"
    onclick={() => goto(resolve("/(workspace)/recap"))}
  >
    See the recap
  </Button>
{/snippet}
{#snippet links()}
  <Text as="span" size="small" level="muted">
    {describeLinks(people, suggestions.length)}
  </Text>
{/snippet}

<SettingsGroup
  bind:ref={section}
  id="people"
  title="People in Team"
  hint={team.data
    ? "Everyone you work with, from the tickets in Notion. GitHub is optional."
    : "Everyone you work with, from the tickets in Notion."}
  actions={people.length > 0 ? openRecap : undefined}
>
  {#if error}
    <ErrorBanner title="Could not load the people" {error} />
  {:else if !isLoaded}
    <LoadingState size="sm" label="Loading the people…" />
  {:else}
    {#if people.length > 0}
      <TeamConstellation
        {people}
        tickets={tickets.data ?? []}
        {chantiers}
        sprint={sprint?.name}
        hasTeam={!!team.data}
        bind:active
        bind:pinned
      />
      <Section
        level={3}
        size="caption"
        title="In this order everywhere"
        actions={team.data ? links : undefined}
      >
        <PeopleList
          {people}
          {works}
          sprint={sprint?.name}
          {suggestions}
          members={members.all}
          myLogin={team.data?.login}
          onChange={(changed) => change.mutate(changed)}
          onPickMember={pickMember}
          highlighted={active ?? pinned}
          onPoint={(id) => (active = id)}
        />
      </Section>
    {/if}

    {#if everyone.data?.length === 0}
      <InlineMessage
        action={{
          label: "Open the sprints",
          onClick: () => goto(resolve("/(workspace)/sprints")),
        }}
      >
        The people come from the tickets in Notion. Sync a sprint first.
      </InlineMessage>
    {:else}
      <PeopleToAdd
        everyone={everyone.data ?? []}
        {people}
        missingMembers={picked.data?.missingMembers ?? []}
        sprint={sprint?.name}
        onAdd={({ id, name, isMe }) =>
          change.mutate({ kind: "add", id, name, isMe })}
      />
    {/if}
    {#if team.data && isToPush}
      <Text size="small" level="muted" role="status">
        The next push shares these people, and their GitHub accounts, with your
        team.
      </Text>
    {/if}
  {/if}

  {#if change.isError}
    <ErrorBanner
      title="Could not change the people"
      error={change.error}
      onDismiss={() => change.reset()}
    />
  {/if}
</SettingsGroup>
