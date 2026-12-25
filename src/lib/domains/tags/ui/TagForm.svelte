<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import FieldColor from "#shared/ui/molecules/FieldColor.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import Form from "#shared/ui/organisms/Form.svelte";

type TagFormProps = (
  | {
      /** Editing an existing tag, possibly only its color. */
      data: {
        name: string;
        color: string;
      };
      mode: "all" | "color";
      onDelete: () => void;
    }
  | {
      /** Creating a tag: needs its name too. */
      data?: never;
      mode: "all";
      onDelete?: never;
    }
) & {
  onSubmit: (name: string, color: string) => void;
};
const { data, mode, onSubmit, onDelete }: TagFormProps = $props();

// Follow the tag (once saved, e.g. renamed from the side panel while this form stays mounted), edited here until then
let editedName = $derived(data?.name ?? "");
let editedColor = $derived(data?.color ?? null);
const valid = $derived(editedName.trim().length > 0 && !!editedColor);
</script>

<Form
  stacked
  onSubmit={() => {
    if (valid) onSubmit(editedName, editedColor!);
  }}
>
  {#if mode === "all"}
    <FieldText bind:value={editedName} label="Name" />
  {/if}
  <FieldColor hideLabel bind:value={editedColor} />
  {#snippet actions()}
    <Button type="submit" disabled={!valid}>
      {data ? "Update" : "Create"}
    </Button>
    {#if data}
      <ConfirmButton variant="danger" onclick={() => onDelete?.()}>
        Delete
      </ConfirmButton>
    {/if}
  {/snippet}
</Form>
