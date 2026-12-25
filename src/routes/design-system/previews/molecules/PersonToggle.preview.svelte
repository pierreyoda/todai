<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Presses or releases it" },
];
</script>

<script lang="ts">
import PersonToggle from "#shared/ui/molecules/PersonToggle.svelte";
import type { Hue } from "#shared/ui/props.ts";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { SvelteSet } from "svelte/reactivity";
import Specimen from "../../Specimen.svelte";

const PEOPLE: { name: string; hue: Hue; completed: number; count: number }[] = [
  { name: "Milo Arden", hue: "blue", completed: 2, count: 3 },
  { name: "Ines Calder", hue: "orange", completed: 3, count: 3 },
  { name: "Tobias Renn", hue: "green", completed: 0, count: 4 },
];
const pressed = new SvelteSet(["Milo Arden"]);
const toggle = (name: string) =>
  pressed.has(name) ? pressed.delete(name) : pressed.add(name);
</script>

<Specimen title="Whose work is shown">
  <Inline role="group" aria-label="People" gap="xs">
    <PersonToggle
      name="Nora Lind"
      label="Nora"
      detail="1 / 4"
      value={25}
      tone="accent"
      highlighted
      pressed={pressed.has("Nora Lind")}
      faded={pressed.size > 0 && !pressed.has("Nora Lind")}
      onclick={() => toggle("Nora Lind")}
    />
    {#each PEOPLE as { name, hue, completed, count } (name)}
      <PersonToggle
        {name}
        label={name.split(" ")[0] ?? name}
        detail={`${completed} / ${count}`}
        value={(completed * 100) / count}
        {hue}
        pressed={pressed.has(name)}
        faded={pressed.size > 0 && !pressed.has(name)}
        onclick={() => toggle(name)}
      />
    {/each}
    <PersonToggle
      name={null}
      sign="…"
      label="Others"
      detail="1 / 2"
      value={50}
      pressed={pressed.has("Others")}
      faded={pressed.size > 0 && !pressed.has("Others")}
      onclick={() => toggle("Others")}
    />
  </Inline>
</Specimen>
