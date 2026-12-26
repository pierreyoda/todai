<script lang="ts">
import ChartTable from "#shared/ui/organisms/charts/ChartTable.svelte";
import Specimen from "../../../Specimen.svelte";

const ROWS = Array.from({ length: 14 }, (_, day) => ({
  key: String(day),
  cells: [`Day ${day + 1}`, String(8 * day), String(186 + 2 * day)],
}));
</script>

<Specimen title="Numbers" stacked>
  <ChartTable label="Points by day" columns={["Day", "Done", "Total"]} rows={ROWS} />
</Specimen>
