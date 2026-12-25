<script lang="ts">
import type { Member } from "#domains/team";
import Badge from "#shared/ui/atoms/Badge.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import {
  animateMoves,
  fadeItemOut,
} from "#shared/ui/behaviors/animateMoves.ts";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import SortableList from "#shared/ui/organisms/SortableList.svelte";
import type { PeopleChange } from "../api/mutations";
import { linkOf, loginsFor } from "../model/github";
import { personAfterDrop } from "../model/selection";
import type { MemberSuggestion, TeamPerson } from "../model/types";
import { plural } from "../model/words";
import type { Work } from "../model/work";
import GitHubAccount from "./GitHubAccount.svelte";
import PersonAvatar from "./PersonAvatar.svelte";

/** The people of the team, in the order that they have everywhere. */
type PeopleListProps = {
  people: readonly TeamPerson[];
  /** What each one does, by their ID. */
  works: ReadonlyMap<string, Work>;
  /** The name of the sprint that `works` is about, if there's one. */
  sprint: string | undefined;
  /** Those that the user didn't refuse. */
  suggestions: readonly MemberSuggestion[];
  members: readonly Member[];
  /** Who the user is in their team, if there's one. */
  myLogin: string | undefined;
  onChange: (change: PeopleChange) => void;
  onPickMember: (person: TeamPerson, login: string | null) => void;
  /** The ID of the one that's pointed, here or in the drawing. */
  highlighted: string | undefined;
  onPoint: (id: string | undefined) => void;
};
const {
  people,
  works,
  sprint,
  suggestions,
  members,
  myLogin,
  onChange,
  onPickMember,
  highlighted,
  onPoint,
}: PeopleListProps = $props();

const logins = $derived(members.map(({ login }) => login));

const describe = ({ id }: TeamPerson): string => {
  const { tickets = 0, chantiers } = works.get(id) ?? {};
  return [
    sprint !== undefined && `${plural(tickets, "ticket")} in ${sprint}`,
    plural(chantiers?.size ?? 0, "chantier"),
  ]
    .filter(Boolean)
    .join(" · ");
};

const remove = async (id: string, button: Element) => {
  await fadeItemOut(button);
  onChange({ kind: "remove", id });
};
</script>

{#snippet you()}
  <Badge variant="outline" size="sm">You</Badge>
{/snippet}

<SortableList
  items={people}
  itemTitle={({ name }) => name}
  label="People in Team"
  class="-mx-2"
  onReorder={({ item: { id }, target, placement }) =>
    onChange({
      kind: "move",
      id,
      before: personAfterDrop(people, id, target.id, placement),
    })}
  {@attach animateMoves}
>
  {#snippet item(person, { handle, dragged })}
    {#snippet avatar()}
      <PersonAvatar {person} size="lg" />
    {/snippet}
    {#snippet account()}
      {#if myLogin !== undefined}
        <GitHubAccount
          name={person.name}
          link={linkOf(person, suggestions, myLogin)}
          logins={loginsFor(person, people, logins, myLogin)}
          onPick={(login) => onPickMember(person, login)}
        />
      {/if}
    {/snippet}
    {#snippet remover()}
      <IconButton
        icon={IconXMark}
        size="xs"
        label={`Remove ${person.name}`}
        onclick={({ currentTarget }) => remove(person.id, currentTarget)}
      />
    {/snippet}
    <ListItem
      as="div"
      size="sm"
      class="min-h-12"
      align="center"
      {handle}
      {dragged}
      highlighted={highlighted === person.id}
      onpointerenter={() => onPoint(person.id)}
      onpointerleave={() => onPoint(undefined)}
      leading={avatar}
      title={person.name}
      marks={person.isMe ? you : undefined}
      detail={describe(person)}
      trailing={account}
      actions={remover}
      showActions
    />
  {/snippet}
</SortableList>
