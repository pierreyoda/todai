<script lang="ts">
import Input from "#shared/ui/atoms/Input.svelte";
import { Combobox } from "#shared/ui/behaviors/combobox.svelte.ts";
import ComboboxList from "#shared/ui/organisms/ComboboxList.svelte";
import Specimen from "../../Specimen.svelte";

const PLACES = [
  { value: "harbor", label: "Harbor", detail: "South" },
  { value: "lighthouse", label: "Lighthouse", detail: "West" },
];
let typed = $state("");
let input = $state<HTMLInputElement>();
const id = $props.id();
const combobox = new Combobox({
  id,
  options: () => PLACES,
  typed: () => typed,
  creatable: () => false,
  searched: () => false,
  onPick: ({ label }) => {
    typed = label;
    combobox.hide();
  },
});
</script>

<Specimen title="Under an input" stacked>
  <Input
    {...combobox.input}
    aria-label="Place"
    bind:value={typed}
    bind:ref={input}
    oninput={() => combobox.search()}
    onblur={() => combobox.hide()}
    onkeydown={(event) => void combobox.handleKeydown(event)}
  />
  <ComboboxList
    {combobox}
    anchor={input?.parentElement ?? undefined}
    label="Places"
    searching={false}
    emptyText="No result"
    searchingText="Searching…"
    createLabel={(text) => text}
  />
</Specimen>
