<script lang="ts">
import type { ClassValue } from "svelte/elements";
import {
  type Chantier,
  PROGRESS_FILLS,
  PROGRESS_LABELS,
  progressParts,
} from "#domains/planning";
import BarList from "#shared/ui/organisms/charts/BarList.svelte";
import type { ChartBar } from "#shared/ui/organisms/charts/types.ts";
import { resolve } from "$app/paths";
import { type ChantierPart, chantierParts } from "../model/chantierParts";
import type { Scope } from "../model/scope";
import { formatNumber } from "../model/words";
import ChartCard from "./ChartCard.svelte";

/** What the tickets of a sprint weigh in each chantier, and how far they are. */
type ChantierPartsCardProps = {
  scope: Scope;
  chantiers: readonly Chantier[];
  class?: ClassValue;
};
const {
  scope,
  chantiers,
  class: extraClass,
}: ChantierPartsCardProps = $props();

const { rows, summary } = $derived(chantierParts(scope, chantiers));

const partsOf = ({ progress }: ChantierPart) =>
  progressParts(progress).filter(({ state }) => state !== "cancelled");
const barOf = (row: ChantierPart): ChartBar => {
  const parts = partsOf(row);
  return {
    key: row.key,
    label: row.label,
    value: row.size,
    text: formatNumber(row.size),
    parts: parts.flatMap(({ state, weight }) =>
      state === "left" || state === "cancelled"
        ? []
        : [{ key: state, size: weight, fill: PROGRESS_FILLS[state] }],
    ),
    description: parts
      .filter(({ weight }) => weight > 0)
      .map(
        ({ state, weight }) =>
          `${formatNumber(weight)} ${PROGRESS_LABELS[state]}`,
      )
      .join(", "),
    color: row.chantier?.color ?? "var(--color-content-muted)",
    swatch: row.chantier !== null,
    href:
      row.chantier === null
        ? undefined
        : resolve("/(workspace)/chantiers/[id]", { id: row.chantier.id }),
  };
};
const title = $derived(
  scope.unit === "points" ? "Points by chantier" : "Tickets by chantier",
);
const numbers = $derived({
  columns: [
    "Chantier",
    "Completed",
    "Almost done",
    "In progress",
    "To do",
    "Total",
  ],
  rows: rows.map((row) => ({
    key: row.key,
    cells: [
      row.label,
      ...partsOf(row).map(({ weight }) => formatNumber(weight)),
      formatNumber(row.size),
    ],
  })),
});
</script>

<ChartCard {title} {summary} {numbers} class={extraClass}>
  <BarList label={title} items={rows.map(barOf)} />
</ChartCard>
