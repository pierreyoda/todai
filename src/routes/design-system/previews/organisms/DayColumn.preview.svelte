<script lang="ts">
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import DayColumn from "#shared/ui/organisms/DayColumn.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Specimen from "../../Specimen.svelte";
</script>

{#snippet note()}
  <IconButton icon={IconDocumentText} size="xs" label="Open the note" />
{/snippet}
{#snippet addNote()}
  <IconButton icon={IconDocumentText} size="xs" label="Add a note" />
{/snippet}

<Specimen title="Days of a week" stacked>
  <DayColumn
    label="Wed 14"
    fullLabel="Wednesday, October 14, 2026"
    detail="Today"
    today
    actions={note}
  >
    <List items={["Paint the door", "Clean the lamp"]} label="Tickets">
      {#snippet item(title)}<ListItem {title} size="sm" />{/snippet}
    </List>
  </DayColumn>
  <DayColumn label="Tue 13" selected empty="No tickets" />
  <DayColumn label="Mon 12" extraActions={addNote} empty="No tickets" />
</Specimen>
