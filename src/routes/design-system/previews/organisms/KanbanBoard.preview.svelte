<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Space", action: "Takes the card, then drops it" },
  { keys: "Up, Down", action: "Move the taken card in its column" },
  { keys: "Left, Right", action: "Move it to another column" },
  { keys: "Escape", action: "Puts it back" },
];
</script>

<script lang="ts">
  import Avatar from "#shared/ui/atoms/Avatar.svelte";
  import Badge from "#shared/ui/atoms/Badge.svelte";
  import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import ProgressBar from "#shared/ui/atoms/ProgressBar.svelte";
  import IconEllipsisVertical from "#shared/ui/icons/IconEllipsisVertical.svelte";
  import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
  import DropdownTrigger from "#shared/ui/molecules/DropdownTrigger.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import TagLabel from "#shared/ui/molecules/TagLabel.svelte";
  import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
  import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
  import KanbanBoard from "#shared/ui/organisms/KanbanBoard.svelte";
  import KanbanCard from "#shared/ui/organisms/KanbanCard.svelte";
  import KanbanColumn from "#shared/ui/organisms/KanbanColumn.svelte";
  import List from "#shared/ui/organisms/List.svelte";
  import Draggable from "#shared/ui/wrappers/Draggable.svelte";
  import DropZone from "#shared/ui/wrappers/DropZone.svelte";
  import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
  import Specimen from "../../Specimen.svelte";

  const YELLOW = RGB_COLOR_PRESETS[3].color;
  const BLUE = RGB_COLOR_PRESETS[9].color;

  const COLUMNS = [
    { id: "todo", title: "To do", tone: "neutral" },
    { id: "urgent", title: "Urgent", tone: "danger" },
    { id: "doing", title: "Doing", tone: "info" },
    { id: "done", title: "Done", tone: "success" },
  ] as const;
  type Column = (typeof COLUMNS)[number]["id"];
  type Card = { id: string; title: string; column: Column };

  let opened = $state("");
  let cards = $state.raw<Card[]>([
    { id: "a", title: "Paint the door", column: "todo" },
    { id: "b", title: "Order a new lamp for the lighthouse", column: "todo" },
    { id: "c", title: "Repair the stairs", column: "doing" },
    { id: "d", title: "Write to the harbor", column: "done" },
  ]);

  const move = (
    id: string,
    column: Column,
    next?: { target: string; placement: "before" | "after" },
  ) => {
    const card = cards.find((other) => other.id === id);
    if (!card || next?.target === id) return;
    const others = cards.filter((other) => other !== card);
    const index = others.findIndex((other) => other.id === next?.target);
    cards = others.toSpliced(
      index < 0 ? others.length : index + (next?.placement === "after" ? 1 : 0),
      0,
      { ...card, column },
    );
  };
</script>

<Specimen title="Cards to move" stacked>
  <KanbanBoard label="Works">
    {#each COLUMNS as { id: column, title, tone } (column)}
      {@const shown = cards.filter((card) => card.column === column)}
      <KanbanColumn
        {title}
        {tone}
        count={shown.length}
        countLabel={`${shown.length} cards`}
        detail={column === "doing" ? "3 h" : undefined}
        hint="Drop a card here"
        accepts="works"
        onDrop={({ id }) => move(id, column)}
      >
        <List items={shown} gap="sm" label={title}>
          {#snippet item(card)}
            <DropZone
              as="li"
              accepts="works"
              gap="sm"
              onDrop={({ id }, placement) =>
                move(id, column, { target: card.id, placement })}
            >
              <Draggable item={card} group="works" layout="board">
                {#snippet children({ dragged })}
                  <KanbanCard
                    title={card.title}
                    completed={column === "done"}
                    {dragged}
                    meta={card.id === "c" ? undefined : meta}
                    progress={card.id === "c" ? progress : undefined}
                  >
                    {#snippet leading()}
                      <Checkbox
                        shape="round"
                        checked={column === "done"}
                        aria-label={`Completed: ${card.title}`}
                        onchange={() =>
                          move(card.id, column === "done" ? "todo" : "done")}
                      />
                    {/snippet}
                    {#snippet actions()}
                      <Dropdown>
                        <DropdownTrigger>
                          {#snippet children(attributes)}
                            <IconButton
                              icon={IconEllipsisVertical}
                              size="xs"
                              label={`Actions for “${card.title}”`}
                              {...attributes}
                            />
                          {/snippet}
                        </DropdownTrigger>
                        <DropdownMenu placement="bottom-end" keepOpenOnClick={false}>
                          {#each COLUMNS as target (target.id)}
                            <DropdownItem
                              disabled={target.id === column}
                              onclick={() => move(card.id, target.id)}
                            >
                              Move to {target.title}
                            </DropdownItem>
                          {/each}
                        </DropdownMenu>
                      </Dropdown>
                    {/snippet}
                  </KanbanCard>
                {/snippet}
              </Draggable>
            </DropZone>
          {/snippet}
        </List>
      </KanbanColumn>
    {/each}
  </KanbanBoard>
</Specimen>
{#snippet meta()}
  <TagLabel name="Lighthouse" color={YELLOW} />
{/snippet}
{#snippet progress()}
  <ProgressBar value={2} max={5} size="sm" label="Tasks done" />
{/snippet}

<Specimen title="Cards to open, with larger headers" stacked>
  <KanbanBoard label="People" columns="fixed" padding="sm" class="h-72">
    {#each ["Harbor team", "Lighthouse team"] as name (name)}
      <KanbanColumn title={name} subtitle="3 tickets" stickyHeader>
        {#snippet leading()}<Avatar {name} />{/snippet}
        {#snippet marks()}<Badge size="sm">You</Badge>{/snippet}
        {#snippet header()}
          <ProgressBar value={40} size="sm" label="Done" />
        {/snippet}
        <List items={["Default", "Selected", "Set aside"]} gap="sm" label={name}>
          {#snippet item(state)}
            <KanbanCard
              as="li"
              title={state}
              onOpen={() => (opened = `${state}, ${name}`)}
              titleLines={2}
              selected={state === "Selected"}
              color={state === "Selected" ? BLUE : undefined}
              muted={state === "Set aside"}
            >
              {#snippet footer()}<TagLabel name="Pier" color={BLUE} />{/snippet}
            </KanbanCard>
          {/snippet}
        </List>
      </KanbanColumn>
    {/each}
    <KanbanColumn title="Nobody" subtitle="No tickets" stickyHeader empty hint="Nothing to show" />
  </KanbanBoard>
  <Text role="note">Opened: {opened}</Text>
</Specimen>
