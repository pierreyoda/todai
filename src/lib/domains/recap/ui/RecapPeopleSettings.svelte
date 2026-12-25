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
import Button from "#shared/ui/atoms/Button.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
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

<section
  bind:this={section}
  id="recap-people" class="card" aria-labelledby="recap-people-title">
  <header>
    <div class="min-w-0 flex-1">
      <h3 id="recap-people-title" class="title">People in Team Recap</h3>
      <p class="hint">
        Each one gets a column. They come from the tickets in Notion, and don't
        need todai or GitHub.
      </p>
    </div>
    {#if people.length > 0}
      <Button variant="secondary" size="sm" onclick={() => goto("/recap")}>
        See the recap
      </Button>
    {/if}
  </header>

  {#if error}
    <ErrorBanner title="Could not load the people" {error} />
  {:else if !isLoaded}
    <p class="hint" role="status">Loading the people…</p>
  {:else}
    {#each recap.data?.missingMembers ?? [] as { login, personId, name } (login)}
      <div class="missing">
        <p class="min-w-0 flex-1">
          <strong>{name}</strong> is in your GitHub team, but not in the recap.
        </p>
        <Button
          variant="secondary"
          size="sm"
          aria-label={`Add ${name}`}
          onclick={() =>
            change.mutate({
              kind: "add",
              id: personId,
              name,
              isMe: members.isMe(login),
            })}
        >
          Add
        </Button>
      </div>
    {/each}

    {#if people.length > 0}
      <div class="group">
        <h4 class="label">
          {people.length === 1 ? "1 column" : `${people.length} columns, in this order`}
        </h4>
        <RecapPeopleOrder
          {people}
          onChange={(changed) => change.mutate(changed)}
        />
        {#if team.data && isToPush}
          <p class="hint" role="status">
            The next push shares these names with your team.
          </p>
        {/if}
      </div>
    {/if}

    {#if ticketPeople.length === 0}
      <div class="missing">
        <p class="min-w-0 flex-1">
          The people come from the tickets in Notion. Sync a sprint first.
        </p>
        <Button variant="secondary" size="sm" onclick={() => goto("/sprints")}>
          Open the sprints
        </Button>
      </div>
    {:else}
      <div class="group">
        <div class="labels">
          <h4 class="label">Everyone in Notion</h4>
          {#if sprint}
            <span class="label">Tickets in {sprint.name}</span>
          {/if}
        </div>
        <SearchField
          bind:value={search}
          label={`Search ${ticketPeople.length} people`}
        />
        <ul class="everyone" aria-label="Everyone in Notion">
          {#each found as person (person.id)}
            {@const recapPerson = picked.get(person.id)}
            <li class="row">
              <label class="choice">
                <input
                  type="checkbox"
                  bind:checked={
                    () => !!recapPerson, (checked) => toggle(person, checked)
                  }
                />
                <MemberAvatar name={person.name} isMe={person.isMe} />
                <span class="name">{person.name}</span>
                {#if person.isMe}
                  <span class="tag">You</span>
                {/if}
              </label>
              {#if recapPerson && team.data}
                {#if person.isMe && recapPerson.githubLogin === team.data.login}
                  <span class="login">{recapPerson.githubLogin}</span>
                {:else}
                  <FieldSelect
                    class="member w-40!"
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
                <span class="count">{person.tickets}</span>
              {/if}
            </li>
          {:else}
            <li class="hint">Nobody has this name.</li>
          {/each}
        </ul>
      </div>
    {/if}
  {/if}

  {#if change.isError}
    <ErrorBanner
      title="Could not change the people"
      error={change.error}
      onDismiss={() => change.reset()}
    />
  {/if}
</section>

<style lang="postcss">
  @reference "tailwindcss";

  /* As the card of the team */
  .card {
    @apply flex flex-col gap-4 rounded-xl bg-white/3 p-4 ring-1 ring-white/10;
  }

  header {
    @apply flex items-start gap-3;
  }

  .title {
    @apply text-[15px]/[22px] font-semibold text-white;
  }

  .hint {
    @apply text-[13px]/5 text-slate-400;
  }

  .missing {
    @apply flex items-center gap-3 rounded-lg bg-pink-400/6 p-3 text-[13px]/5 text-slate-300 ring-1 ring-pink-400/20;
    strong {
      @apply font-medium text-white;
    }
  }

  .group {
    @apply flex flex-col gap-2;
  }

  .labels {
    @apply flex items-baseline justify-between gap-3;
  }

  .label {
    @apply text-xs/4 font-medium text-slate-400;
  }

  /* Scrolls alone, for the search and the columns to stay in view. Its padding is for the outlines */
  .everyone {
    @apply -mx-1 flex max-h-96 flex-col overflow-y-auto overscroll-contain px-1;
  }

  .row {
    @apply flex min-h-10 shrink-0 items-center gap-3 border-t border-white/5 first:border-t-0;
  }

  .choice {
    @apply flex min-w-0 flex-1 cursor-pointer items-center gap-2.5 py-2;

    input {
      @apply size-4 shrink-0 accent-pink-500 scheme-dark;
    }
  }

  .name {
    @apply min-w-0 truncate text-sm/5 text-white;
  }

  .tag {
    @apply shrink-0 rounded px-1.5 text-[11px]/[18px] font-semibold text-slate-300 ring-1 ring-white/15;
  }

  /* Lighter than in a form: there's one on each row */
  .row :global(.member select) {
    @apply bg-transparent py-0.5 text-[13px]/6;
  }

  .login {
    @apply w-40 shrink-0 truncate pl-3 text-sm/5 text-slate-400;
  }

  .count {
    @apply w-8 shrink-0 text-right text-[13px]/5 text-slate-400 tabular-nums;
  }
</style>
