<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  {
    keys: "Tab",
    action: "Moves between the past steps, the fields and the buttons",
  },
  { keys: "Enter", action: "In a text field, goes to the next step" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import FieldText from "#shared/ui/molecules/FieldText.svelte";
  import Wizard from "#shared/ui/organisms/Wizard.svelte";
  import Specimen from "../../Specimen.svelte";

  const steps = [
    { id: "boat", title: "Boat", hint: "The one that leaves the harbor" },
    { id: "crew", title: "Crew" },
    { id: "route", title: "Route", hint: "Where it goes" },
  ];
  const values = $state<Record<string, string>>({ boat: "", crew: "", route: "" });
  let current = $state(0);
  let finished = $state(false);
</script>

<Specimen title="Some steps" stacked>
  <Wizard
    label="Prepare a trip"
    {steps}
    bind:current
    canContinue={values[steps[current].id].trim() !== ""}
    onFinish={() => (finished = true)}
    class="max-w-md"
  >
    {#snippet children({ id, title })}
      <FieldText label={`Name of the ${title.toLowerCase()}`} bind:value={values[id]} />
    {/snippet}
  </Wizard>
  <Text role="status">{finished ? "Finished" : `Step ${current + 1}`}</Text>
</Specimen>

<Specimen title="An error on the last step" stacked>
  <Wizard
    label="Failed trip"
    {steps}
    current={2}
    error="The sea is too rough"
    onFinish={() => {}}
    class="max-w-md"
  >
    {#snippet children()}<Text>Nothing to fill in</Text>{/snippet}
  </Wizard>
</Specimen>
