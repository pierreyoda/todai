<script lang="ts">
import type { ClassValue } from "svelte/elements";
import ProgressBarPart from "#shared/ui/atoms/ProgressBarPart.svelte";
import type { ProgressFill } from "#shared/ui/atoms/progress.ts";
import Text from "#shared/ui/atoms/Text.svelte";
import IconGitHub from "#shared/ui/icons/IconGitHub.svelte";
import SegmentedControl from "#shared/ui/molecules/SegmentedControl.svelte";
import Constellation from "#shared/ui/organisms/charts/Constellation.svelte";
import { colorOf } from "#shared/ui/props.ts";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { resolve } from "$app/paths";
import { avatarOf } from "../model/avatar";
import {
  ghostsOf,
  lightsOf,
  type Scope,
  type TeamChantier,
  teamAtWork,
} from "../model/constellation";
import { shortNames } from "../model/names";
import type { PeopleTickets, TeamPerson } from "../model/types";
import {
  alsoCancelled,
  describeChantier,
  describePerson,
  describeTeam,
  plural,
} from "../model/words";
import PersonAvatar from "./PersonAvatar.svelte";

/** The people of the team around the chantiers that they work on. As large as its container. */
type TeamConstellationProps = {
  people: readonly TeamPerson[];
  tickets: readonly PeopleTickets[];
  chantiers: readonly TeamChantier[];
  /** The name of the sprint that `tickets` is about, if there's one. */
  sprint: string | undefined;
  hasTeam: boolean;
  /** Bindable: the ID of who stays highlighted, or that of a chantier, if any. */
  pinned?: string;
  /** For its placement only. */
  class?: ClassValue;
};
let {
  people,
  tickets,
  chantiers,
  sprint,
  hasTeam,
  pinned = $bindable(),
  class: extraClass,
}: TeamConstellationProps = $props();

let picked = $state<Scope>("sprint");
const scope = $derived(sprint === undefined ? "chantiers" : picked);
const team = $derived(
  teamAtWork(tickets, people, chantiers, { scope, hasTeam }),
);
const names = $derived(shortNames(people));
/** E.g. " in Sprint 24". */
const where = $derived(
  scope === "sprint" && sprint !== undefined ? ` in ${sprint}` : "",
);
</script>

{#snippet scopes()}
  {#if sprint !== undefined}
    <SegmentedControl
      label="Tickets of the drawing"
      size="sm"
      options={[
        { value: "sprint", label: sprint },
        { value: "chantiers", label: "Chantiers" },
      ]}
      bind:value={picked}
    />
  {/if}
{/snippet}

{#snippet fact(fill: ProgressFill, text: string)}
  <Inline as="span" gap="xs" class="ml-1 shrink-0">
    <ProgressBarPart {fill} tone={fill === "dotted" ? "neutral" : "accent"} />
    <Text as="span" size="small">{text}</Text>
  </Inline>
{/snippet}

{#snippet words(highlighted: string | undefined)}
  {@const person = team.people.find(({ id }) => id === highlighted)}
  {@const chantier = team.chantiers.find(({ key }) => key === highlighted)}
  {#if person}
    <Inline class="min-w-0">
      <PersonAvatar {person} />
      <Text as="span" size="small" weight="medium" level="strong">
        {person.name}
      </Text>
      <Text as="span" size="small" level="muted" truncate>
        {describePerson(person, where)}
      </Text>
    </Inline>
  {:else if chantier}
    <Inline class="min-w-0">
      <Inline as="span" gap="xs">
        {#each chantier.people.slice(0, 5) as person (person.id)}
          <PersonAvatar {person} />
        {/each}
      </Inline>
      <Text as="span" size="small" weight="medium" level="strong" truncate>
        {chantier.name}
      </Text>
      <Text as="span" size="small" level="muted" truncate>
        {describeChantier(chantier, where)}
      </Text>
      {#if chantier.progress}
        <!-- With what tells each part in the ring -->
        {@const { percent, facts } = chantier.progress}
        {@render fact("solid", `${percent}% completed`)}
        {#each facts as { label, count, fill } (label)}
          {@render fact(fill, `${count} ${label}`)}
        {/each}
      {/if}
    </Inline>
  {:else}
    <Text size="small" level="muted">
      {describeTeam(team, where)}
    </Text>
  {/if}
{/snippet}

<Constellation
  label="Who works on what"
  people={team.people.map((it) => ({
    key: it.id,
    name: it.name,
    label: names.get(it.id) ?? it.name,
    title: `${it.name}: ${plural(it.tickets, "ticket")}${where}${alsoCancelled(it.cancelled)}`,
    color: colorOf(avatarOf(it)),
    value: it.tickets,
    linked: !hasTeam || it.githubLogin !== null,
  }))}
  groups={team.chantiers.map(({ key, name, progress, tickets, cancelled }) => ({
    key,
    label: name,
    title: `${name}: ${plural(tickets, "ticket")}${where}${alsoCancelled(cancelled)}`,
    parts: progress?.parts,
    ghost: progress?.ghost,
    href:
      key === "others"
        ? undefined
        : resolve("/(workspace)/chantiers/[id]", { id: key }),
  }))}
  lines={team.lines.map((line) => ({
    person: line.personId,
    group: line.chantierKey,
    value: line.tickets,
    lights: lightsOf(line),
    ghosts: ghostsOf(line),
  }))}
  mark={hasTeam ? IconGitHub : undefined}
  bind:pinned
  class={extraClass}
  corner={scopes}
  caption={words}
/>
