<script lang="ts">
import { MemberAvatar } from "#domains/team";
import Chip from "#shared/ui/molecules/Chip.svelte";
import SortableList from "#shared/ui/organisms/SortableList.svelte";
import type { RecapChange } from "../api/mutations";
import { personAfterDrop } from "../model/people";
import type { RecapPerson } from "../model/types";

/** The people of Team Recap, in the order of its columns. */
type RecapPeopleOrderProps = {
  people: readonly RecapPerson[];
  onChange: (change: RecapChange) => void;
};
const { people, onChange }: RecapPeopleOrderProps = $props();
</script>

<SortableList
  items={people}
  itemTitle={({ name }) => name}
  label="Columns of Team Recap"
  orientation="horizontal"
  gap="sm"
  onReorder={({ item: { id }, target, placement }) =>
    onChange({
      kind: "move",
      id,
      before: personAfterDrop(people, id, target.id, placement),
    })}
>
  {#snippet item(person, { handle })}
    <Chip
      label={person.name}
      removeLabel={`Remove ${person.name} from Team Recap`}
      onRemove={() => onChange({ kind: "remove", id: person.id })}
    >
      {#snippet leading()}
        <span class="-ml-2 flex items-center">
          {@render handle?.()}
          <MemberAvatar name={person.name} isMe={person.isMe} />
        </span>
      {/snippet}
    </Chip>
  {/snippet}
</SortableList>
