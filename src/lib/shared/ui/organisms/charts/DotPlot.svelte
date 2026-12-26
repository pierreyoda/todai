<script lang="ts">
import { tick } from "svelte";
import type { ClassValue } from "svelte/elements";
import { rovingFocus } from "../../behaviors/rovingFocus";
import DropdownItem from "../../molecules/DropdownItem.svelte";
import Dropdown from "../Dropdown.svelte";
import DropdownMenu from "../DropdownMenu.svelte";
import { axisTicks } from "./axes";
import ChartTip from "./ChartTip.svelte";
import { lanesOf, stacksOf } from "./dots";
import { type ChartDot, type ChartDotRow, detailsText } from "./types";

/**
 * Some things by row, along an axis from 0: each dot is a button. Those that are too many for their place are a single
 * dot, that opens their list. A single stop of the Tab key, where the arrows go from one to the next.
 */
type DotPlotProps = {
  /** What it's about, for screen readers. */
  label: string;
  rows: readonly ChartDotRow[];
  /** The end of its axis: those after it are at its end, with their value. */
  max: number;
  /** After the last value of its axis, e.g. "days". */
  unit: string;
  /** From which value it's shaded, for what needs attention. */
  shadedFrom?: number;
  onOpen: (key: string) => void;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  label,
  rows,
  max,
  unit,
  shadedFrom,
  onOpen,
  class: extraClass,
}: DotPlotProps = $props();

/** In pixels: half of a dot, with some room around it, and of one for several. */
const HALF = { dot: 6, group: 13 };
/** Between two dots, one above the other. */
const LANE = 13;
const MIN_ROW = 44;
/** On each side of the axis. */
const PADDING = 12;

let root = $state<HTMLElement>();
let width = $state(0);
let track = $state(0);

const end = $derived(Math.max(max, 1));
const ticks = $derived(axisTicks(end, 3).filter((value) => value <= end));
const shareOf = (value: number) => Math.min(value, end) / end;
const at = (value: number) => `${100 * shareOf(value)}%`;

type Stack = {
  dots: ChartDot[];
  value: number;
  /** Its value, next to it. */
  mark?: string;
  /** Whether there's no room for it after the dot. */
  isBefore: boolean;
};
const placed = $derived(
  rows.map((row) => {
    const stacks = stacksOf(row.dots).map((dots): Stack => {
      const [{ value, tone }] = dots;
      const isMarked = dots.length === 1 && (tone === "warning" || value > end);
      return {
        dots,
        value,
        mark: isMarked ? String(value) : undefined,
        isBefore: shareOf(value) * track + 24 > track + PADDING,
      };
    });
    const lanes = lanesOf(
      stacks.map(({ dots, value, mark, isBefore }) => {
        const half = dots.length > 1 ? HALF.group : HALF.dot;
        const marked = half + (mark ? 3 + 7 * mark.length : 0);
        return {
          x: shareOf(value) * track,
          before: isBefore ? marked : half,
          after: isBefore ? half : marked,
          lanes: dots.length > 1 ? 1 : 0,
        };
      }),
    );
    const extents = stacks.map(({ dots }, i) => {
      const half = dots.length > 1 ? HALF.group : HALF.dot;
      return [lanes[i] * LANE - half, lanes[i] * LANE + half];
    });
    const above = Math.min(0, ...extents.map(([from]) => from));
    const below = Math.max(0, ...extents.map(([, to]) => to));
    return {
      ...row,
      height: Math.max(MIN_ROW, below - above + 14),
      /** Where its line is, for the dots to be in the middle. */
      shift: -(above + below) / 2,
      stacks: stacks.map((stack, i) => ({ ...stack, lane: lanes[i] })),
    };
  }),
);

const nameOf = ({ dots }: Stack, row: ChartDotRow) =>
  dots.length > 1
    ? `${dots.length} in ${row.label}, ${dots[0].value} ${unit}`
    : detailsText(dots[0].details);

let pointed = $state<{ dots: ChartDot[]; row: string; x: number; y: number }>();
const show = (element: HTMLElement, { dots }: Stack, row: ChartDotRow) => {
  const from = root?.getBoundingClientRect();
  const { left, right, bottom } = element.getBoundingClientRect();
  if (!from) return;
  pointed = {
    dots,
    row: row.label,
    x: (left + right) / 2 - from.left,
    y: bottom - from.top + 4,
  };
};
const hide = () => (pointed = undefined);
const details = $derived(
  pointed &&
    (pointed.dots.length > 1
      ? {
          title: `${pointed.dots.length} in ${pointed.row}`,
          lines: [{ text: `${pointed.dots[0].value} ${unit}` }],
        }
      : pointed.dots[0].details),
);

/** The list of a dot for several ones. */
let opened = $state<{ dots: ChartDot[]; anchor: HTMLElement }>();
let isOpen = $state(false);
let wasOpen = false;
const press = async (element: HTMLElement, { dots }: Stack) => {
  if (dots.length === 1) {
    hide();
    onOpen(dots[0].key);
    return;
  }
  // Pressing it already closed its list
  if (wasOpen) return;
  opened = { dots, anchor: element };
  hide();
  await tick();
  isOpen = true;
};
</script>

<div bind:this={root} bind:clientWidth={width} class={["chart", extraClass]}>
  <div
    class="rows"
    role="group"
    aria-label={label}
    {@attach rovingFocus({ items: "button", orientation: "both", loop: false })}
  >
    {#each placed as row (row.key)}
      <div class="row" style:height={`${row.height}px`}>
        <span class="name">{row.label}</span>
        <div class="track">
          {#if shadedFrom !== undefined && shadedFrom < end}
            <span class="shade" style:left={at(shadedFrom)}></span>
          {/if}
          <span class="line" style:margin-top={`${row.shift}px`}></span>
          {#each row.stacks as stack (stack.dots[0].key)}
            {@const isGroup = stack.dots.length > 1}
            <button
              type="button"
              class={["dot", isGroup && "several", stack.dots[0].tone]}
              style:left={at(stack.value)}
              style:margin-top={`${row.shift + stack.lane * LANE}px`}
              aria-label={nameOf(stack, row)}
              aria-haspopup={isGroup ? "menu" : undefined}
              aria-expanded={isGroup
                ? isOpen && opened?.dots[0].key === stack.dots[0].key
                : undefined}
              onpointerdown={() =>
                (wasOpen =
                  isOpen && opened?.dots[0].key === stack.dots[0].key)}
              onclick={(event) => {
                if (event.detail === 0) wasOpen = false;
                press(event.currentTarget, stack);
              }}
              onpointerenter={(event) => show(event.currentTarget, stack, row)}
              onpointerleave={hide}
              onfocus={(event) => {
                if (event.currentTarget.matches(":focus-visible"))
                  show(event.currentTarget, stack, row);
              }}
              onblur={hide}
            >
              {#if isGroup}{stack.dots.length}{/if}
              {#if stack.mark}
                <span class={["number", stack.isBefore && "before"]}>{stack.mark}</span>
              {/if}
            </button>
          {/each}
        </div>
      </div>
    {/each}
  </div>
  <div class="row axis" aria-hidden="true">
    <span></span>
    <div class="track" bind:clientWidth={track}>
      {#each ticks as value, i (value)}
        <span class={["tick", value === end && "last"]} style:left={at(value)}>
          {value}{i === ticks.length - 1 ? ` ${unit}` : ""}
        </span>
      {/each}
    </div>
  </div>
  {#if pointed && details}
    <ChartTip {details} x={pointed.x} y={pointed.y} {width} />
  {/if}
  {#if opened}
    <Dropdown bind:open={isOpen} anchor={opened.anchor}>
      <DropdownMenu label={`${opened.dots.length} ${label}`} compact keepOpenOnClick={false}>
        {#each opened.dots as dot (dot.key)}
          <DropdownItem onclick={() => onOpen(dot.key)}>
            {dot.details.title}
          </DropdownItem>
        {/each}
      </DropdownMenu>
    </Dropdown>
  {/if}
</div>

<style lang="postcss">
  @reference "../../theme.css";

  .chart {
    @apply @container relative min-w-0;
  }

  .row {
    @apply grid grid-cols-[minmax(0,6rem)_minmax(0,1fr)] items-center gap-5 @min-[28rem]:grid-cols-[minmax(0,9rem)_minmax(0,1fr)];
  }

  .name {
    @apply line-clamp-2 text-body text-content-strong;
  }

  .track {
    @apply relative mr-3 h-full;
  }

  /* From one row to the next, and up to the end */
  .shade {
    @apply absolute inset-y-0 -right-3 bg-fill;
  }

  .line {
    @apply absolute top-1/2 -right-3 -left-3 h-px bg-line;
  }

  .dot {
    @apply absolute top-1/2 size-3.5 -translate-1/2 cursor-pointer rounded-full focus-ring;
    --dot-color: var(--color-content-muted);
    &::before {
      @apply absolute inset-0.5 rounded-full bg-(--dot-color) content-[""];
      @apply transition-transform duration-fast;
      box-shadow: 0 0 0 1.5px var(--color-surface-page);
    }
    &:is(:hover, :focus-visible) {
      @apply z-raised;
      &::before {
        @apply scale-130;
      }
    }
  }
  .warning {
    --dot-color: var(--color-warning);
  }

  .several {
    @apply flex size-6 items-center justify-center text-caption font-semibold text-surface-page tabular-nums;
    &::before {
      @apply inset-0 -z-10;
    }
    @apply isolate;
  }

  .number {
    @apply pointer-events-none absolute top-1/2 left-full -translate-y-1/2 pl-0.5 text-small font-medium text-content-strong tabular-nums;
  }
  .before {
    @apply right-full left-auto pr-0.5 pl-0;
  }

  .axis {
    @apply h-6 text-small text-content-muted tabular-nums;
  }
  .tick {
    @apply absolute bottom-0 -translate-x-1/2 whitespace-nowrap;
  }
  .last {
    @apply right-0 left-auto! -mr-3 translate-x-0;
  }
</style>
