<script lang="ts">
import AvatarStack from "#shared/ui/molecules/AvatarStack.svelte";
import Specimen from "../../Specimen.svelte";

const people = [
  { name: "Nora Lind", tone: "accent", highlighted: true },
  { name: "Milo Arden", hue: "blue" },
  { name: "Ines Calder", hue: "orange" },
  { name: "Tobias Renn", hue: "green" },
  { name: "Lena Voss", hue: "pink" },
  { name: "Oskar Dahl", hue: "yellow" },
] as const;
</script>

<Specimen title="A few people">
  <AvatarStack people={people.slice(0, 3)} />
</Specimen>
<Specimen title="More than it shows">
  <AvatarStack {people} />
</Specimen>
<Specimen title="Those who give way">
  <AvatarStack
    people={people
      .slice(0, 4)
      .map((person, i) => ({ ...person, faded: i !== 1 }))}
  />
</Specimen>
