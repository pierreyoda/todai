<script lang="ts">
import { attachDraggable, attachDroppable } from "@thisux/sveltednd";
import { MemberAvatar } from "#domains/team";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import type { RecapChange } from "../api/mutations";
import { personAfterDrop, personAfterStep } from "../model/people";
import type { RecapPerson } from "../model/types";

/** The people of Team Recap, in the order of its columns: moved with the pointer, or with Alt and the arrows. */
type RecapPeopleOrderProps = {
  people: readonly RecapPerson[];
  onChange: (change: RecapChange) => void;
};
const { people, onChange }: RecapPeopleOrderProps = $props();

const DROP_GROUP = "recap-people";
type DraggedPerson = Pick<RecapPerson, "id">;

const hintId = $props.id();
let dragged = $state<string | null>(null);
/** Told to screen readers once someone moved from the keyboard. */
let moved = $state("");

const names = $state<Record<string, HTMLElement>>({});
/** Who's being moved from the keyboard: moving their element takes the focus from it. */
let toFocus: string | null = null;
$effect(() => {
  if (people.length === 0 || toFocus === null) return;
  names[toFocus]?.focus();
  toFocus = null;
});

const onkeydown = (event: KeyboardEvent, { id, name }: RecapPerson) => {
  if (!event.altKey || event.metaKey || event.ctrlKey) return;
  const step = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[
    event.key
  ] as -1 | 1 | undefined;
  if (!step) return;
  event.preventDefault();
  const before = personAfterStep(people, id, step);
  if (before === undefined) return;
  const place = people.findIndex((person) => person.id === id) + step + 1;
  toFocus = id;
  onChange({ kind: "move", id, before });
  moved = `${name}: column ${place} of ${people.length}`;
};
</script>

<ul class="people" aria-label="Columns of Team Recap">
  {#each people as person (person.id)}
    <li
      class={["person", dragged === person.id && "dragged"]}
      {@attach attachDroppable<DraggedPerson>(() => ({
        container: person.id,
        containerGroup: DROP_GROUP,
        direction: "horizontal",
        attributes: { dragOverClass: "drop-target" },
        callbacks: {
          onDrop: ({ draggedItem: { id }, dropPosition }) => {
            if (!dropPosition || id === person.id) return;
            const before = personAfterDrop(people, id, person.id, dropPosition);
            onChange({ kind: "move", id, before });
          },
        },
      }))}
      {@attach attachDraggable<DraggedPerson>(() => ({
        container: person.id,
        containerGroup: DROP_GROUP,
        dragData: { id: person.id },
        interactive: [".remove"],
        attributes: { draggingClass: "grabbed" },
        callbacks: {
          // Once its drag image is taken, so that it isn't dimmed too
          onDragStart: () => setTimeout(() => (dragged = person.id)),
          onDragEnd: () => setTimeout(() => (dragged = null)),
        },
      }))}
    >
      <span
        class="name"
        bind:this={names[person.id]}
        role="button"
        tabindex="0"
        aria-describedby={hintId}
        title="Drag to change the order, or press Alt with an arrow"
        onkeydown={(event) => onkeydown(event, person)}
      >
        <MemberAvatar name={person.name} isMe={person.isMe} />
        {person.name}
      </span>
      <button
        type="button"
        class="remove"
        title="Remove from Team Recap"
        aria-label={`Remove ${person.name} from Team Recap`}
        onclick={() => onChange({ kind: "remove", id: person.id })}
      >
        <IconXMark />
      </button>
    </li>
  {/each}
</ul>
<span id={hintId} hidden>Press Alt with an arrow to move this column</span>
<span class="sr-only" role="status">{moved}</span>

<style lang="postcss">
  @reference "tailwindcss";

  .people {
    @apply flex flex-wrap gap-2;
  }

  .person {
    @apply relative flex max-w-full cursor-grab items-center rounded-full bg-white/5 pr-1 ring-1 ring-white/10 ring-inset;
    @apply hover:bg-white/8;

    &.dragged {
      @apply opacity-40;
    }
  }

  /* Where a dragged person would go: a line centered in the gap */
  .person:global(.drop-left)::before,
  .person:global(.drop-right)::after {
    @apply w-0.5 rounded-full bg-pink-400;
  }
  .person:global(.drop-left)::before {
    @apply -left-1.25;
  }
  .person:global(.drop-right)::after {
    @apply -right-1.25;
  }

  .name {
    @apply flex min-w-0 items-center gap-2 truncate rounded-full py-1 pr-1 pl-1 text-[13px]/5 text-white select-none;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .remove {
    @apply grid size-5 shrink-0 cursor-pointer place-items-center rounded-full text-slate-400 transition-colors hover:bg-white/10 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;

    > :global(svg) {
      @apply size-3.5;
    }
  }
</style>
