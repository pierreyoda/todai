<script lang="ts" generics="Key extends string">
import { type NotionColor, NotionColorDot } from "#core/integrations";
import Text from "#shared/ui/atoms/Text.svelte";
import Chip from "#shared/ui/molecules/Chip.svelte";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import DropdownSelect from "#shared/ui/molecules/DropdownSelect.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { fitInRow } from "../model/changes";

type Item = {
  key: Key;
  name: string;
  /** Notion's. */
  color?: NotionColor;
  /** What sets it apart, e.g. "current". */
  mark?: string;
  /** In a menu only, e.g. its days. */
  detail?: string;
};

/** What to set a value of the selected tickets to: next to each other if there's room, else in a menu. */
type ChoiceRowProps = {
  label: string;
  items: readonly Item[];
  /** Bindable. `null` to keep the value: picking the same one again. */
  picked: Key | null;
  /** The width it can take, in pixels. */
  room: number;
  /** Whether its choices are aligned with those of another row. */
  aligned?: boolean;
};
let {
  label,
  items,
  picked = $bindable(),
  room,
  aligned = false,
}: ChoiceRowProps = $props();

const pickedItem = $derived(items.find(({ key }) => key === picked));
const isInline = $derived(
  fitInRow(
    items.map(({ name, mark = "" }) => name + mark),
    label,
    room,
  ),
);
const toggle = (key: Key) => (picked = key === picked ? null : key);
</script>

{#if isInline}
  <Inline gap="xs" role="group" aria-label={label}>
    <Text
      as="span"
      size="control"
      aria-hidden="true"
      class={["mr-1.5 shrink-0", aligned && "min-w-11"]}
    >
      {label}
    </Text>
    {#each items as item (item.key)}
      {#snippet dot()}
        {#if item.color}<NotionColorDot color={item.color} />{/if}
      {/snippet}
      <Chip
        label={item.name}
        detail={item.mark}
        leading={item.color ? dot : undefined}
        selected={item.key === picked}
        muted={item.key !== picked}
        aria-pressed={item.key === picked}
        class="shrink-0"
        onclick={() => toggle(item.key)}
      />
    {/each}
  </Inline>
{:else}
  <Dropdown>
    <DropdownSelect size="sm" none={!pickedItem} class="max-w-56">
      {#snippet leading()}
        <Text as="span" size="control">{label}</Text>
        {#if pickedItem?.color}
          <NotionColorDot color={pickedItem.color} />
        {/if}
      {/snippet}
      {pickedItem?.name ?? "Choose"}
    </DropdownSelect>
    <DropdownMenu keepOpenOnClick={false}>
      {#each items as item (item.key)}
        {#snippet dot()}
          {#if item.color}<NotionColorDot color={item.color} />{/if}
        {/snippet}
        <DropdownItem
          selected={item.key === picked}
          leading={item.color ? dot : undefined}
          detail={[item.mark, item.detail].filter(Boolean).join(" · ")}
          onclick={() => toggle(item.key)}
        >
          {item.name}
        </DropdownItem>
      {/each}
    </DropdownMenu>
  </Dropdown>
{/if}
