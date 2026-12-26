<script lang="ts">
import { area, curveLinear, curveStepBefore, line as lineOf } from "d3-shape";
import { untrack } from "svelte";
import { cubicOut } from "svelte/easing";
import type { ClassValue } from "svelte/elements";
import { prefersReducedMotion, Tween } from "svelte/motion";
import { axisTicks, columnAt, labelsThatFit, spread, widthOf } from "./axes";
import ChartTip from "./ChartTip.svelte";
import { type ChartDetails, type ChartLine, detailsText } from "./types";

/**
 * How some values change over time, from 0. Pointing at it shows the details of a point, as the arrow keys do. As wide as
 * its container: with little room, the names of its curves are above it rather than at their ends.
 */
type LineChartProps = {
  /** What it's about, for screen readers. */
  label: string;
  /** The bounds of its axis, in any unit of time. */
  from: number;
  to: number;
  /** In order: where the values of the curves are, and what they tell. */
  points: readonly { at: number; details: ChartDetails }[];
  /** From the back to the front. */
  lines: readonly ChartLine[];
  /** The columns of its axis: `short` is for when there's no room for their labels. */
  ticks: readonly {
    at: number;
    until: number;
    label: string;
    short?: string;
  }[];
  /** What to compare the curves with, in dashes. */
  reference?: { label: string; path: readonly { at: number; value: number }[] };
  /** Some times that differ from the others, e.g. weekends. */
  bands?: readonly { from: number; to: number }[];
  /** A moment that matters. */
  mark?: { at: number; label: string } | null;
  /** Between which moments the main curve likely gets to `value`. */
  range?: { from: number; to: number; value: number; label: string } | null;
  format?: (value: number) => string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  label,
  from,
  to,
  points,
  lines,
  ticks,
  reference,
  bands = [],
  mark,
  range,
  format = String,
  class: extraClass,
}: LineChartProps = $props();

const id = $props.id();
const HEIGHT = 250;
const BOTTOM = 26;
const LABEL_HEIGHT = 16;
/** Less has no room for the names of the curves at their ends. */
const WIDE = 560;

let width = $state(0);
const isWide = $derived(width >= WIDE);
const TOP = $derived(mark ? 24 : 12);

const most = $derived(
  Math.max(
    0,
    ...lines.flatMap(({ values }) => values),
    ...(reference?.path.map(({ value }) => value) ?? []),
    range?.value ?? 0,
  ),
);
// Some room above the highest one, for its name
const steps = $derived(axisTicks(most * 1.1, 5));
const top = $derived(steps.at(-1) ?? 1);

/** All that moves when the data changes, one after the other. */
const targets = $derived([
  top,
  ...lines.flatMap(({ values }) => values),
  ...(reference?.path.map(({ value }) => value) ?? []),
]);
const moving = new Tween(
  untrack(() => targets),
  {
    easing: cubicOut,
    interpolate: (a, b) => (t) =>
      a.length === b.length ? b.map((it, i) => a[i] + (it - a[i]) * t) : b,
  },
);
$effect(() => {
  moving.set(targets, { duration: prefersReducedMotion.current ? 0 : 300 });
});
const drawn = $derived.by(() => {
  // At once for a new point: there's nothing to move it from
  const all =
    moving.current.length === targets.length ? moving.current : targets;
  let at = 1;
  const take = (count: number) => {
    at += count;
    return all.slice(at - count, at);
  };
  return {
    top: all[0],
    lines: lines.map(({ values }) => take(values.length)),
    reference: take(reference?.path.length ?? 0),
  };
});

const lastAt = $derived(points.at(-1)?.at ?? from);
const LEFT = $derived(
  12 + Math.max(...steps.map((step) => widthOf(format(step)))),
);
/** What the names of the curves need after the end, if they end close to it. */
const RIGHT = $derived.by(() => {
  if (!isWide) return 12;
  const names = Math.max(
    ...lines
      .filter(({ shape }) => shape !== "steps")
      .map(({ label, values }) => widthOf(`${label} ${values.at(-1)}`)),
    0,
  );
  const share = to > from ? (lastAt - from) / (to - from) : 1;
  return Math.max(12, names + 14 - (1 - share) * (width - LEFT - 12));
});
const x = (at: number) =>
  LEFT + ((at - from) / (to - from || 1)) * (width - LEFT - RIGHT);
const y = (value: number) =>
  HEIGHT - BOTTOM - (value / (drawn.top || 1)) * (HEIGHT - BOTTOM - TOP);

const pathOf = (values: readonly number[], { shape }: ChartLine) =>
  lineOf<number>()
    .x((_, i) => x(points[i].at))
    .y((value) => y(value))
    .curve(shape === "steps" ? curveStepBefore : curveLinear)(values) ?? "";
const areaOf = (values: readonly number[]) =>
  area<number>()
    .x((_, i) => x(points[i].at))
    .y0(y(0))
    .y1((value) => y(value))(values) ?? "";

const shownTicks = $derived.by(() => {
  const isRoomy = ticks.every(
    ({ at, until, label }) => x(until) - x(at) >= widthOf(label) + 4,
  );
  const all = ticks.map(({ at, until, label, short }) => {
    const text = isRoomy ? label : (short ?? label);
    return { at, text, x: (x(at) + x(until)) / 2, width: widthOf(text) };
  });
  const fits = labelsThatFit(all, { from: LEFT - 8, to: width });
  return all.map((tick, i) => ({ ...tick, isShown: fits[i] }));
});

const referenceEnd = $derived.by(() => {
  const last = reference?.path.at(-1);
  if (!isWide || !reference || !last) return undefined;
  const width = widthOf(reference.label);
  const end = { x: x(last.at), y: y(drawn.reference.at(-1) ?? 0) };
  const before = reference.path.at(-2);
  /** How much lower it is where its name starts. */
  const drop = before
    ? ((y(drawn.reference.at(-2) ?? 0) - end.y) * width) /
      (end.x - x(before.at))
    : 0;
  return {
    ...end,
    nameY: end.y + Math.max(0, drop) + 18,
    // Else it's named with the curves, which end there too
    isAlone: end.x - x(lastAt) > width,
  };
});

type Name = {
  key: string;
  label: string;
  value?: string;
  x: number;
  y: number;
  anchor: "start" | "end";
};
/** The name and the last value of each curve, at its end. */
const names = $derived.by((): Name[] => {
  if (!isWide || points.length === 0) return [];
  const end = x(lastAt);
  const all = lines.map((line, i): Name => {
    const value = line.values.at(-1) ?? 0;
    const place = {
      key: line.key,
      label: line.label,
      value: format(value),
      y: y(drawn.lines[i].at(-1) ?? value) + 4,
    };
    // Above it for what goes in steps: at its left, there's nothing over it
    if (line.shape !== "steps")
      return { ...place, x: end + 10, anchor: "start" };
    const isRoomy = end - LEFT > widthOf(`${line.label} ${place.value}`);
    return {
      ...place,
      y: place.y - 12,
      x: isRoomy ? end : LEFT + 2,
      anchor: isRoomy ? "end" : "start",
    };
  });
  if (reference && referenceEnd && !referenceEnd.isAlone) {
    const { x, y } = referenceEnd;
    const { label } = reference;
    all.push({ key: "reference", label, x: x + 10, y: y + 4, anchor: "start" });
  }
  const after = all.filter(({ anchor, x }) => anchor === "start" && x > end);
  const places = spread(
    after.map((it) => it.y),
    { gap: LABEL_HEIGHT, min: TOP + 4, max: HEIGHT - BOTTOM - 4 },
  );
  return all.map((it) => {
    const i = after.indexOf(it);
    return i < 0 ? it : { ...it, y: places[i] };
  });
});
/** The point that the details are about. */
let active = $state<number>();
let root = $state<HTMLElement>();
const current = $derived(
  active === undefined ? undefined : Math.min(active, points.length - 1),
);
const shown = $derived(current === undefined ? undefined : points[current]);
const told = $derived(shown ?? points.at(-1));

const point = (event: PointerEvent) => {
  const place = event.clientX - (root?.getBoundingClientRect().left ?? 0);
  active = columnAt(
    points.map(({ at }) => x(at)),
    place,
  );
};
const leave = () => {
  active = root?.matches(":focus-visible") ? current : undefined;
};
const onkeydown = (event: KeyboardEvent) => {
  if (event.isComposing || event.altKey || event.metaKey || event.ctrlKey)
    return;
  const last = points.length - 1;
  const from = current ?? last;
  const next = {
    ArrowLeft: Math.max(0, from - 1),
    ArrowDown: Math.max(0, from - 1),
    ArrowRight: Math.min(last, from + 1),
    ArrowUp: Math.min(last, from + 1),
    Home: 0,
    End: last,
  }[event.key];
  if (event.key === "Escape" && active !== undefined) active = undefined;
  else if (next !== undefined) active = next;
  else return;
  event.preventDefault();
};
</script>

<div class={["chart", extraClass]}>
  {#if !isWide}
    <!-- The chart tells the same to screen readers -->
    <div class="legend" aria-hidden="true">
      {#each lines as line (line.key)}
        <span class="item">
          <span class="key" style:background={line.color}></span>
          {line.label}
          <span class="value">{format(line.values.at(-1) ?? 0)}</span>
        </span>
      {/each}
      {#if reference}
        <span class="item"><span class="key dashed"></span>{reference.label}</span>
      {/if}
    </div>
  {/if}
  <!-- Its value is the point that it tells -->
  <div
    bind:this={root}
    bind:clientWidth={width}
    class="plot"
    style:height={`${HEIGHT}px`}
    role="slider"
    tabindex="0"
    aria-label={label}
    aria-valuemin={0}
    aria-valuemax={Math.max(0, points.length - 1)}
    aria-valuenow={current ?? Math.max(0, points.length - 1)}
    aria-valuetext={told ? detailsText(told.details) : undefined}
    {onkeydown}
    onfocus={() => {
      if (root?.matches(":focus-visible")) active ??= points.length - 1;
    }}
    onblur={() => (active = undefined)}
    onpointermove={point}
    onpointerleave={leave}
  >
    {#if width > 0}
      <svg {width} height={HEIGHT} aria-hidden="true">
        {#each bands as band (band.from)}
          <rect
            class="band"
            x={x(band.from)}
            y={TOP}
            width={x(band.to) - x(band.from)}
            height={HEIGHT - BOTTOM - TOP}
          />
        {/each}
        {#each steps as step (step)}
          <line
            class={["grid", step === 0 && "base"]}
            x1={LEFT}
            x2={width - RIGHT}
            y1={y(step)}
            y2={y(step)}
          />
          <text x={LEFT - 8} y={y(step) + 4} text-anchor="end">
            {format(step)}
          </text>
        {/each}
        {#each shownTicks as tick (tick.at)}
          <line
            class="grid base"
            x1={x(tick.at)}
            x2={x(tick.at)}
            y1={y(0)}
            y2={y(0) + 4}
          />
          {#if tick.isShown}
            <text x={tick.x} y={HEIGHT - 6} text-anchor="middle">{tick.text}</text>
          {/if}
        {/each}
        {#if mark}
          {@const isLate = x(mark.at) + widthOf(mark.label) > width}
          <line class="mark" x1={x(mark.at)} x2={x(mark.at)} y1={4} y2={y(0)} />
          <text
            class="strong"
            x={x(mark.at) + (isLate ? -6 : 6)}
            y={13}
            text-anchor={isLate ? "end" : "start"}
          >
            {mark.label}
          </text>
        {/if}
        {#each lines as line, i (line.key)}
          {#if line.main}
            {@const values = drawn.lines[i]}
            {#if range}
              {@const goal = y(range.value)}
              <path
                class="range"
                style:fill={line.color}
                d={`M${x(lastAt)} ${y(values.at(-1) ?? 0)}L${x(range.from)} ${goal}H${x(range.to)}Z`}
              />
              <line
                class="goal"
                style:stroke={line.color}
                x1={x(range.from)}
                x2={x(range.to)}
                y1={goal}
                y2={goal}
              />
            {/if}
            <path class="area" style:fill={line.color} d={areaOf(values)} />
          {/if}
        {/each}
        {#if reference}
          <path
            class="reference"
            d={lineOf<number>()
              .x((_, i) => x(reference.path[i].at))
              .y((value) => y(value))(drawn.reference)}
          />
        {/if}
        {#each lines as line, i (line.key)}
          {@const path = pathOf(drawn.lines[i], line)}
          {#if line.estimatedUntil}
            {@const until = x(line.estimatedUntil)}
            <clipPath id={`${id}-${line.key}-before`}>
              <rect x={0} y={0} width={Math.max(0, until)} height={HEIGHT} />
            </clipPath>
            <clipPath id={`${id}-${line.key}-after`}>
              <rect x={until} y={0} width={Math.max(0, width - until)} height={HEIGHT} />
            </clipPath>
            <path
              class="line estimated"
              style:stroke={line.color}
              d={path}
              clip-path={`url(#${id}-${line.key}-before)`}
            />
          {/if}
          <path
            class="line"
            style:stroke={line.color}
            d={path}
            clip-path={line.estimatedUntil
              ? `url(#${id}-${line.key}-after)`
              : undefined}
          />
          {#if line.main && points.length > 0}
            <circle
              class="end"
              style:fill={line.color}
              cx={x(lastAt)}
              cy={y(drawn.lines[i].at(-1) ?? 0)}
              r={5}
            />
          {/if}
        {/each}
        {#if range}
          {@const half = widthOf(range.label) / 2}
          <text
            class="strong"
            x={Math.min((x(range.from) + x(range.to)) / 2, width - half)}
            y={y(range.value) - 10}
            text-anchor="middle"
          >
            {range.label}
          </text>
        {/if}
        {#if reference && referenceEnd?.isAlone}
          <text x={referenceEnd.x} y={referenceEnd.nameY} text-anchor="end">
            {reference.label}
          </text>
        {/if}
        {#each names as name (name.key)}
          <text x={name.x} y={name.y} text-anchor={name.anchor}>
            {name.label}
            {#if name.value}<tspan class="strong">{name.value}</tspan>{/if}
          </text>
        {/each}
        {#if shown && current !== undefined}
          <line
            class="cursor"
            x1={x(shown.at)}
            x2={x(shown.at)}
            y1={TOP}
            y2={y(0)}
          />
          {#each lines as line, i (line.key)}
            <circle
              class="end"
              style:fill={line.color}
              cx={x(shown.at)}
              cy={y(drawn.lines[i][current])}
              r={4}
            />
          {/each}
        {/if}
      </svg>
    {/if}
    {#if shown}
      <ChartTip details={shown.details} x={x(shown.at)} y={TOP} {width} />
    {/if}
  </div>
</div>

<style lang="postcss">
  @reference "../../theme.css";

  .chart {
    @apply flex min-w-0 flex-col gap-2;
  }

  .plot {
    @apply relative w-full min-w-0 cursor-default rounded-md focus-ring;
  }

  /* Never wider than its container, which its own width follows */
  svg {
    @apply absolute inset-0 overflow-visible;
  }

  text {
    @apply fill-content-muted text-small tabular-nums;
    /* Readable over a curve */
    paint-order: stroke;
    stroke: var(--color-surface-page);
    stroke-width: 3px;
    stroke-linejoin: round;
  }

  .strong {
    @apply fill-content-strong font-medium;
  }

  .band {
    @apply fill-fill;
  }

  .grid {
    @apply stroke-line-subtle;
  }
  .base {
    @apply stroke-line-strong;
  }
  .mark {
    @apply stroke-content-muted;
  }
  .cursor {
    @apply stroke-line-strong;
  }

  .line {
    @apply fill-none;
    stroke-width: 2px;
    stroke-linejoin: round;
    stroke-linecap: round;
  }
  .estimated {
    stroke-dasharray: 0 5;
  }

  .reference {
    @apply fill-none stroke-content-muted;
    stroke-width: 1.5px;
    stroke-dasharray: 6 4;
  }

  .area {
    opacity: 0.12;
  }
  .range {
    opacity: 0.18;
  }
  .goal {
    stroke-width: 4px;
    stroke-linecap: round;
  }

  .end {
    stroke: var(--color-surface-page);
    stroke-width: 2px;
  }

  .legend {
    @apply flex flex-wrap gap-x-4 gap-y-1 text-small text-content-muted;
  }
  .item {
    @apply inline-flex items-center gap-1.5;
  }
  .key {
    @apply h-0.5 w-3 shrink-0 rounded-full;
  }
  .dashed {
    @apply h-0 rounded-none border-t border-dashed border-content-muted;
  }
  .value {
    @apply font-medium text-content-strong tabular-nums;
  }
</style>
