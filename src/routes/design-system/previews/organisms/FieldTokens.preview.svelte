<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Letters", action: "Search" },
  { keys: "Down arrow, Up arrow", action: "Open the list, and move in it" },
  { keys: "Enter", action: "Adds the option" },
  { keys: "Backspace", action: "In the empty field, removes the last value" },
  { keys: "Escape", action: "Closes the list" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import FieldTokens from "#shared/ui/organisms/FieldTokens.svelte";
  import Specimen from "../../Specimen.svelte";

  const TAGS = [
    { value: "harbor", label: "Harbor", color: "var(--color-hue-blue)" },
    { value: "lighthouse", label: "Lighthouse", color: "var(--color-hue-pink)" },
    { value: "pier", label: "Pier", color: "var(--color-hue-green)" },
    { value: "island", label: "Island" },
  ];
  let tags = $state(["harbor"]);
  let boats = $state<string[]>([]);
</script>

<Specimen title="Values" stacked>
  <FieldTokens
    label="Tags"
    options={TAGS}
    bind:values={tags}
    hint="What it's about"
  />
  <FieldTokens
    label="Boats"
    placeholder="Two at most"
    options={[{ value: "Gull", label: "Gull" }]}
    creatable
    max={2}
    bind:values={boats}
  />
  <Text role="status">
    Tags: {tags.join(", ") || "none"}. Boats: {boats.join(", ") || "none"}.
  </Text>
</Specimen>

<Specimen title="States" stacked>
  <FieldTokens
    label="With an error"
    error="Pick a tag"
    required
    options={TAGS}
    values={[]}
  />
  <FieldTokens
    label="Disabled"
    disabled
    options={TAGS}
    values={["harbor", "pier"]}
  />
</Specimen>
