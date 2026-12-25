<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Moves between the fields and the buttons" },
  { keys: "Enter", action: "In a text field, sends the form" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import FieldText from "#shared/ui/molecules/FieldText.svelte";
  import FieldTextArea from "#shared/ui/molecules/FieldTextArea.svelte";
  import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
  import Form from "#shared/ui/organisms/Form.svelte";
  import Specimen from "../../Specimen.svelte";

  let sent = $state(0);
  const onSubmit = () => sent++;
</script>

<Specimen title="With its buttons" stacked>
  <Form {onSubmit} class="max-w-md" aria-label="With its buttons">
    <FieldText label="Name of the boat" />
    <FieldTextArea label="Notes" rows={2} />
    {#snippet actions()}
      <Button variant="ghost">Cancel</Button>
      <Button type="submit">Save</Button>
    {/snippet}
  </Form>
  <Text role="status">Sent {sent} times</Text>
</Specimen>

<Specimen title="Small, with its button out of it" stacked>
  <Form id="small-form" {onSubmit} class="max-w-xs" aria-label="Small">
    <FieldText label="Name of the harbor" />
  </Form>
  <Button type="submit" form="small-form" variant="secondary" class="self-start">
    Create
  </Button>
</Specimen>

<Specimen title="Pending" stacked>
  <Form {onSubmit} pending stacked class="max-w-xs" aria-label="Pending">
    <FieldText label="Name of the lamp" />
    {#snippet actions()}
      <Button type="submit" pending>Update</Button>
      <Button variant="danger">Delete</Button>
    {/snippet}
  </Form>
</Specimen>

<Specimen title="Errors" stacked>
  <Form {onSubmit} class="max-w-md" error="A boat already has this name" aria-label="Error" />
  <Form {onSubmit} class="max-w-md" aria-label="Error with a detail">
    {#snippet error()}
      <ErrorBanner title="Could not save the boat" error="The disk is full" />
    {/snippet}
  </Form>
</Specimen>
