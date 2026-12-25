<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { untrack } from "svelte";
import { dateToTodaiDate } from "#core/time";
import { sprintsQueryOptions } from "#domains/planning";
import {
  createTeamMembers,
  MemberAvatar,
  pushPreviewQueryOptions,
  teamQueryOptions,
} from "#domains/team";
import Badge from "#shared/ui/atoms/Badge.svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import List from "#shared/ui/organisms/List.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import SettingsGroup from "#shared/ui/wrappers/SettingsGroup.svelte";
import { goto } from "$app/navigation";
import { page } from "$app/state";
import { createChangeRecapMutation } from "../api/mutations";
import {
  recapPeopleQueryOptions,
  ticketPeopleQueryOptions,
} from "../api/queries";
import { findPeople, isSelectionToPush } from "../model/people";
import { sprintToOpen } from "../model/sprint";
import type { TicketPerson } from "../model/types";
import RecapPeopleOrder from "./RecapPeopleOrder.svelte";

/** Picks the people of Team Recap, among those who have tickets in Notion. */

const team = createQuery(() => teamQueryOptions);
const members = createTeamMembers();
const sprints = createQuery(() => sprintsQueryOptions);
const sprint = $derived(
  sprints.data && sprintToOpen(sprints.data, dateToTodaiDate(new Date())),
);
const recap = createQuery(() => ({
  ...recapPeopleQueryOptions(team.data?.login ?? null),
  enabled: team.data !== undefined,
}));
const everyone = createQuery(() => ({
  ...ticketPeopleQueryOptions(sprint?.id ?? null),
  enabled: sprints.data !== undefined,
}));
const change = createChangeRecapMutation();

/** What a push would publish: nobody's name before one. */
const preview = createQuery(() => ({
  ...pushPreviewQueryOptions,
  enabled: !!team.data,
}));
const isToPush = $derived(isSelectionToPush(preview.data ?? []));

const people = $derived(recap.data?.people ?? []);
const ticketPeople = $derived(everyone.data ?? []);
/** Each one read, whatever the others are: a query only tells the changes of what was read of it. */
const isLoaded = $derived(
  [recap.data, everyone.data].every((data) => data !== undefined),
);
const picked = $derived(new Map(people.map((person) => [person.id, person])));

/** Led there from Team Recap: once it's as tall as it will be. */
let section = $state<HTMLElement>();
$effect(() => {
  if (isLoaded && page.url.hash === "#recap-people")
    untrack(() => section?.scrollIntoView());
});

const uid = $props.id();
let search = $state("");
const found = $derived(findPeople(ticketPeople, search));

const toggle = ({ id, name, isMe }: TicketPerson, isPicked: boolean) =>
  change.mutate(
    isPicked ? { kind: "add", id, name, isMe } : { kind: "remove", id },
  );

/** Who a person of the recap can be in the team: not the user, if they're there too. */
const memberOptions = $derived([
  { value: null, label: "Not on GitHub" },
  ...members.all
    .filter(
      ({ login }) =>
        !members.isMe(login) || !people.some((person) => person.isMe),
    )
    .map(({ login }) => ({ value: login, label: login })),
]);
const error = $derived(recap.error ?? everyone.error ?? sprints.error);
</script>

{#snippet you()}
  <Badge variant="outline" size="sm">You</Badge>
{/snippet}
{#snippet openRecap()}
  <Button variant="secondary" size="sm" onclick={() => goto("/recap")}>
    See the recap
  </Button>
{/snippet}
{#snippet sprintName()}
  <Text as="span" size="small" level="muted">Tickets in {sprint?.name}</Text>
{/snippet}

<SettingsGroup
  bind:ref={section}
  id="recap-people"
  title="People in Team Recap"
  hint="Each one gets a column. They come from the tickets in Notion, and don't need todai or GitHub."
  actions={people.length > 0 ? openRecap : undefined}
>
  {#if error}
    <ErrorBanner title="Could not load the people" {error} />
  {:else if !isLoaded}
    <LoadingState size="sm" label="Loading the people…" />
  {:else}
    {#each recap.data?.missingMembers ?? [] as { login, personId, name } (login)}
      <InlineMessage
        action={{
          label: "Add",
          description: `Add ${name}`,
          onClick: () =>
            change.mutate({
              kind: "add",
              id: personId,
              name,
              isMe: members.isMe(login),
            }),
        }}
      >
        <Text as="strong" level="strong" weight="medium">{name}</Text> is in your
        GitHub team, but not in the recap.
      </InlineMessage>
    {/each}

    {#if people.length > 0}
      <Section
        level={3}
        size="caption"
        title={people.length === 1
          ? "1 column"
          : `${people.length} columns, in this order`}
      >
        <RecapPeopleOrder
          {people}
          onChange={(changed) => change.mutate(changed)}
        />
        {#if team.data && isToPush}
          <Text size="small" level="muted" role="status">
            The next push shares these names with your team.
          </Text>
        {/if}
      </Section>
    {/if}

    {#if ticketPeople.length === 0}
      <InlineMessage
        action={{ label: "Open the sprints", onClick: () => goto("/sprints") }}
      >
        The people come from the tickets in Notion. Sync a sprint first.
      </InlineMessage>
    {:else}
      <Section
        level={3}
        size="caption"
        title="Everyone in Notion"
        actions={sprint ? sprintName : undefined}
      >
        <SearchField
          bind:value={search}
          label={`Search ${ticketPeople.length} people`}
        />
        <!-- Scrolls alone, for the search and the columns to stay in view -->
        <ScrollArea contained class="-mx-2 max-h-96">
          <List
            items={found}
            divided
            label="Everyone in Notion"
            empty="Nobody has this name."
          >
            {#snippet item(person)}
              {@const recapPerson = picked.get(person.id)}
              {@const id = `${uid}-${person.id}`}
              {#snippet choice()}
                <Inline>
                  <Checkbox
                    {id}
                    bind:checked={
                      () => !!recapPerson, (checked) => toggle(person, checked)
                    }
                  />
                  <MemberAvatar name={person.name} isMe={person.isMe} />
                </Inline>
              {/snippet}
              {#snippet details()}
                {#if recapPerson && team.data}
                  {#if person.isMe && recapPerson.githubLogin === team.data.login}
                    <Text as="span" level="muted" truncate class="w-40">
                      {recapPerson.githubLogin}
                    </Text>
                  {:else}
                    <FieldSelect
                      class="w-40"
                      size="sm"
                      label={`${person.name} on GitHub`}
                      title="Who they are in your GitHub team"
                      hideLabel
                      options={memberOptions}
                      bind:value={
                        () => recapPerson.githubLogin,
                        (login) =>
                          change.mutate({ kind: "member", id: person.id, login })
                      }
                    />
                  {/if}
                {/if}
                {#if sprint}
                  <Text as="span" level="muted" align="end" tabular class="inline-block w-8">
                    {person.tickets}
                  </Text>
                {/if}
              {/snippet}
              <ListItem
                size="sm"
                class="min-h-9"
                for={id}
                leading={choice}
                title={person.name}
                marks={person.isMe ? you : undefined}
                trailing={details}
              />
            {/snippet}
          </List>
        </ScrollArea>
      </Section>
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
