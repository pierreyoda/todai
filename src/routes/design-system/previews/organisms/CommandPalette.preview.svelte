<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Letters", action: "Search" },
  { keys: "Down arrow, Up arrow", action: "Move from a result to the next" },
  { keys: "Enter", action: "Opens the result" },
  { keys: "Command and Enter", action: "Opens it in its other way" },
  { keys: "Escape", action: "Closes it, back to its button" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconCheckCircle from "#shared/ui/icons/IconCheckCircle.svelte";
  import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
  import IconFlag from "#shared/ui/icons/IconFlag.svelte";
  import IconPlus from "#shared/ui/icons/IconPlus.svelte";
  import IconRing from "#shared/ui/icons/IconRing.svelte";
  import CommandPalette, {
    type PaletteGroup,
    type PaletteItem,
  } from "#shared/ui/organisms/CommandPalette.svelte";
  import { matchParts, textOf } from "#shared/utils/textParts.ts";
  import Specimen from "../../Specimen.svelte";

  type Place = Omit<PaletteItem, "label" | "excerpt"> & {
    name: string;
    text?: string;
  };
  const PLACES: { title: string; items: Place[] }[] = [
    {
      title: "Harbors",
      items: [
        {
          id: "harbor",
          name: "Harbor",
          icon: IconRing,
          detail: "South",
          hasAlternate: true,
        },
        {
          id: "jetty",
          name: "Jetée",
          icon: IconRing,
          detail: "North",
          text: "Behind the lighthouse",
          hasAlternate: true,
        },
        {
          id: "old",
          name: "Old harbor",
          icon: IconCheckCircle,
          iconLabel: "Closed",
          completed: true,
        },
      ],
    },
    {
      title: "Boats",
      items: Array.from({ length: 12 }, (_, index) => ({
        id: `boat-${index + 1}`,
        name: `Boat ${index + 1} of the harbor`,
        icon: IconFlag,
      })),
    },
    {
      title: "Logbook",
      items: [
        { id: "log", name: "The day of the storm", icon: IconDocumentText },
      ],
    },
  ];

  let show = $state(false);
  let query = $state("");
  let slow = $state(false);
  let failing = $state(false);
  let searched = $state("");
  let picked = $state("nothing");

  // As a search that takes some time
  $effect(() => {
    const typed = query;
    const timeout = setTimeout(() => (searched = typed), slow ? 600 : 0);
    return () => clearTimeout(timeout);
  });

  const groups = $derived.by((): PaletteGroup[] => {
    const found = PLACES.map(({ title, items }) => ({
      title,
      items: items.flatMap(({ name, text, ...item }): PaletteItem[] => {
        const label = matchParts(name, searched);
        const excerpt = text ? matchParts(text, searched) : undefined;
        const isFound = [label, excerpt ?? []].some((parts) =>
          parts.some(({ match }) => match),
        );
        return !searched || isFound ? [{ ...item, label, excerpt }] : [];
      }),
      note: title === "Boats" ? "More boats match. Type more words." : undefined,
    }));
    const create: PaletteItem = {
      id: "create",
      label: matchParts(`Build “${searched}”`, ""),
      icon: IconPlus,
      keepsOpen: true,
    };
    return [
      ...found,
      { title: "Actions", items: searched === "ship" ? [create] : [] },
    ].filter(({ items }) => items.length > 0);
  });
</script>

<Specimen title="Opened by a button, or by the shortcut of the application">
  <Button
    variant="secondary"
    onclick={() => {
      slow = false;
      failing = false;
      show = true;
    }}
  >
    Search the harbor
  </Button>
  <Button
    variant="secondary"
    onclick={() => {
      slow = true;
      failing = false;
      show = true;
    }}
  >
    With a slow search
  </Button>
  <Button
    variant="secondary"
    onclick={() => {
      slow = false;
      failing = true;
      show = true;
    }}
  >
    With an error
  </Button>
  <Text as="span" role="status">Picked: {picked}</Text>
</Specimen>

<CommandPalette
  bind:show
  bind:query
  label="Search or go to"
  {groups}
  searching={searched !== query}
  error={failing ? "The boats could not be searched." : undefined}
  alternateLabel="show on the map"
  onPick={(item, { alternate }) => {
    picked = `${textOf(item.label)}${alternate ? " on the map" : ""}`;
    show = false;
  }}
/>
