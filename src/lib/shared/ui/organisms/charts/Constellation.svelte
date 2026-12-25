<script lang="ts">
import { type Snippet, untrack } from "svelte";
import type { Attachment } from "svelte/attachments";
import { backOut } from "svelte/easing";
import type { ClassValue } from "svelte/elements";
import { prefersReducedMotion } from "svelte/motion";
import { initials } from "../../../utils/initials";
import ProgressRing from "../../atoms/ProgressRing.svelte";
import type { ProgressPart } from "../../atoms/progress";
import type { IconComponent } from "../../props";
import {
  bendOf,
  type ConstellationGroup,
  type ConstellationLine,
  type ConstellationPerson,
  diameterOf,
  groupWidth,
  type Point,
  placeGroups,
  placePeople,
  pointOn,
  scaleOf,
  textScaleOf,
  thicknessOf,
} from "./constellation";

/**
 * Who does what: people around the groups that they have something in, with lines between them. Pointing at one, or
 * giving it the focus, highlights what it's linked to. A click keeps it so, or opens the page of a group that has one. As
 * large as its container, a flex column with a height: everything in it is larger with more room. Without a frame, to go
 * up to the sides of a page.
 */
type ConstellationProps = {
  /** For screen readers: what it's about. */
  label: string;
  /** Around the groups, from the top right: up to 12. */
  people: readonly ConstellationPerson[];
  /** In the middle: up to `MAX_GROUPS`. */
  groups: readonly ConstellationGroup[];
  lines: readonly ConstellationLine[];
  /** On each person who's linked. */
  mark?: IconComponent;
  /** Bindable: the key of the one that's pointed or that has the focus, if any. */
  active?: string;
  /** Bindable: the key of the one that stays highlighted, if any. */
  pinned?: string;
  /** In its top left corner, e.g. what it's about. */
  corner?: Snippet;
  /** Under it: tells the one that's highlighted in words, from its key, or else all of it. */
  caption?: Snippet<[string | undefined]>;
  /** For its placement only. */
  class?: ClassValue;
};
let {
  label,
  people,
  groups,
  lines,
  mark: Mark,
  active = $bindable(),
  pinned = $bindable(),
  corner,
  caption,
  class: extraClass,
}: ConstellationProps = $props();

/** How far each one floats around its place, in pixels. */
const FLOAT = { person: 5, group: 3 };
/** How long it takes to get close to a new place, in milliseconds. */
const SETTLING = 190;
/** Smooth enough for such slow moves, and half the work. */
const FRAME = 1000 / 30;
/** How long a light takes along its line. */
const TRAVEL = 9000;
/** Those that go out are slower, and only go so far. */
const DRIFT = { duration: 14_000, reach: 0.55 };

let width = $state(0);
let height = $state(0);
const box = $derived({ width, height, people: people.length });
const scale = $derived(scaleOf(box));
const textScale = $derived(textScaleOf(scale));

const highlighted = $derived.by(() => {
  const isThere = (key: string | undefined) =>
    [...people, ...groups].some((it) => it.key === key);
  return [active, pinned].find(isThere);
});
/** What stays bright: everything without a highlight. */
const near = $derived.by(() => {
  if (highlighted === undefined) return undefined;
  const keys = new Set([highlighted]);
  for (const { person, group } of lines) {
    if (person === highlighted) keys.add(group);
    if (group === highlighted) keys.add(person);
  }
  return keys;
});
const isFaded = (key: string) => near !== undefined && !near.has(key);

const maxOf = (items: readonly { value: number }[]) =>
  Math.max(0, ...items.map(({ value }) => value));
const mostOfPerson = $derived(maxOf(people));
const mostOfLine = $derived(maxOf(lines));
const colors = $derived(new Map(people.map(({ key, color }) => [key, color])));
const keyOf = ({ person, group }: ConstellationLine) => `${person} ${group}`;

/** Where each one is to be, and where it is on its way there. */
const targets = $derived.by(() => {
  const all = new Map<string, Point & { float: number }>();
  const peoplePlaces = placePeople(box);
  const groupPlaces = placeGroups(groups.length, box);
  people.forEach(({ key }, i) => {
    const place = peoplePlaces[i];
    if (place) all.set(key, { ...place, float: FLOAT.person });
  });
  groups.forEach(({ key }, i) => {
    const place = groupPlaces[i];
    if (place) all.set(key, { ...place, float: FLOAT.group });
  });
  return all;
});
const places = new Map<string, Point>();
/** Drawn without Svelte: they change at each frame. */
const nodes = new Map<string, HTMLElement>();
const curves = new Map<string, SVGGElement>();

const register =
  <T extends Element>(elements: Map<string, T>, key: string): Attachment<T> =>
  (element) => {
    elements.set(key, element);
    return () => {
      if (elements.get(key) === element) elements.delete(key);
    };
  };

/** `elapsed` since the last one, in milliseconds: everything goes to its place at once without it. */
const draw = (now: number, elapsed?: number) => {
  const isStill = elapsed === undefined;
  const step = isStill ? 1 : 1 - Math.exp(-elapsed / SETTLING);
  let i = 0;
  for (const [key, target] of targets) {
    const drift = isStill ? 0 : target.float;
    const x = target.x + drift * Math.sin(now / 1900 + i * 1.7);
    const y = target.y + drift * Math.cos(now / 2300 + i * 2.3);
    // From the middle, for the new ones
    const place = places.get(key) ?? { x: width / 2, y: height / 2 };
    place.x += (x - place.x) * step;
    place.y += (y - place.y) * step;
    places.set(key, place);
    const node = nodes.get(key);
    if (node)
      node.style.transform = `translate(${place.x.toFixed(2)}px, ${place.y.toFixed(2)}px)`;
    i += 1;
  }
  for (const key of places.keys()) if (!targets.has(key)) places.delete(key);

  lines.forEach((line, i) => {
    const curve = curves.get(keyOf(line));
    const from = places.get(line.person);
    const to = places.get(line.group);
    if (!curve || !from || !to) return;
    const bend = bendOf(from, to);
    const [path, ...moving] = curve.children;
    const lights = moving.slice(0, line.lights);
    const ghosts = moving.slice(line.lights);
    const at = ({ x, y }: Point) => `${x.toFixed(1)} ${y.toFixed(1)}`;
    path?.setAttribute("d", `M${at(from)}Q${at(bend)} ${at(to)}`);
    const put = (light: Element, part: number, opacity: number) => {
      const { x, y } = pointOn(from, bend, to, part);
      light.setAttribute("cx", x.toFixed(1));
      light.setAttribute("cy", y.toFixed(1));
      light.setAttribute("opacity", opacity.toFixed(2));
    };
    lights.forEach((light, j) => {
      const part = isStill
        ? (j + 1) / (lights.length + 1)
        : (now / TRAVEL + j / lights.length + i * 0.37) % 1;
      put(light, part, Math.min(1, 5 * part, 5 * (1 - part)));
    });
    ghosts.forEach((light, j) => {
      const gone = isStill
        ? (j + 1) / (ghosts.length + 1)
        : (now / DRIFT.duration + j / ghosts.length + i * 0.53) % 1;
      put(
        light,
        1 - DRIFT.reach * gone,
        Math.min(1, 5 * gone, 1.4 - 1.4 * gone),
      );
    });
  });
};

/** Whether the user can see it: nothing moves otherwise. */
let isInView = $state(false);
let isPageShown = $state(!document.hidden);
const isMoving = $derived(
  isInView && isPageShown && !prefersReducedMotion.current,
);
const whileInView: Attachment = (element) => {
  const observer = new IntersectionObserver(([entry]) => {
    isInView = entry?.isIntersecting ?? false;
  });
  observer.observe(element);
  return () => observer.disconnect();
};

$effect(() => {
  if (isMoving) {
    let frame = requestAnimationFrame(function next(now) {
      frame = requestAnimationFrame(next);
      const elapsed = now - last;
      // A little less, as frames are never exactly on time
      if (elapsed < FRAME - 4) return;
      last = now;
      untrack(() => draw(now, Math.min(elapsed, 100)));
    });
    let last = performance.now();
    return () => cancelAnimationFrame(frame);
  }
  // Still, but always complete: again after each change
  void [targets, lines];
  if (prefersReducedMotion.current) draw(0);
});

/** Those who are there from the start come one after the other, and the next ones at once. */
let hasStarted = $state(false);
$effect(() => {
  hasStarted = true;
});
const pop = (_: Element, { delay = 0 }: { delay?: number } = {}) => ({
  delay: prefersReducedMotion.current ? 0 : delay,
  duration: prefersReducedMotion.current ? 0 : 450,
  easing: backOut,
  css: (t: number) =>
    `scale: ${Math.max(0, t)}; opacity: ${Math.min(1, 2 * Math.max(0, t))}`,
});
const pin = (key: string) => {
  if (pinned === key) {
    // Even while the pointer is still on it
    pinned = undefined;
    active = undefined;
  } else {
    pinned = key;
  }
};
const release = () => {
  pinned = undefined;
  active = undefined;
};
const leave = (key: string) => {
  if (active === key) active = undefined;
};
const pointing = (key: string) => ({
  onpointerenter: () => {
    active = key;
  },
  onpointerleave: () => leave(key),
  onfocus: () => {
    active = key;
  },
  onblur: () => leave(key),
});
/** Not for a link: its click is to reach the router. */
const pinning = (key: string) => ({
  ...pointing(key),
  onclick: (event: MouseEvent) => {
    event.stopPropagation();
    pin(key);
  },
});
</script>

<!-- Whatever has the focus: WebKit doesn't give it to a button that's clicked -->
<svelte:window
  onkeydown={({ key, defaultPrevented }) => {
    if (key === "Escape" && !defaultPrevented && highlighted !== undefined)
      release();
  }}
/>
<svelte:document
  onvisibilitychange={() => (isPageShown = !document.hidden)}
/>

<div
  class={["constellation", !isMoving && "still", extraClass]}
  {@attach whileInView}
>
  <!-- A click out of everything is a shortcut: Escape does the same -->
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="stage"
    role="group"
    aria-label={label}
    style:--scale={scale}
    style:--text-scale={textScale}
    bind:clientWidth={width}
    bind:clientHeight={height}
    onclick={release}
  >
    <svg class="sky" aria-hidden="true">{@render stars(0)}</svg>
    <svg class="sky late" aria-hidden="true">{@render stars(1)}</svg>
    <svg class="lines" aria-hidden="true">
      {#each lines as line (keyOf(line))}
        <g
          class={[
            "line",
            highlighted !== undefined &&
              highlighted !== line.person &&
              highlighted !== line.group &&
              "faded",
          ]}
          style:--color={colors.get(line.person)}
          {@attach register(curves, keyOf(line))}
        >
          <path
            class={["curve", line.value === 0 && "dashed"]}
            style:stroke-width={thicknessOf(line.value, mostOfLine) * scale}
          />
          {#each { length: line.lights } as _, i (i)}
            <circle class="light" r={2.4 * scale} />
          {/each}
          {#each { length: line.ghosts ?? 0 } as _, i (i)}
            <circle class="ghost" r={2.6 * scale} />
          {/each}
        </g>
      {/each}
    </svg>
    {#each groups as { key, label, title, parts, ghost, href } (key)}
      {@const look = {
        class: [
          "group",
          isFaded(key) && "faded",
          key === highlighted && "highlighted",
        ],
        style: `max-width: ${groupWidth(groups.length, box)}px`,
        "aria-label": title,
      }}
      <div class="node" {@attach register(nodes, key)}>
        {#if href !== undefined}
          <a {href} {...look} {...pointing(key)} in:pop|global>
            {@render about(label, parts, ghost)}
          </a>
        {:else}
          <button
            type="button"
            {...look}
            aria-pressed={pinned === key}
            {...pinning(key)}
            in:pop|global
          >
            {@render about(label, parts, ghost)}
          </button>
        {/if}
      </div>
    {/each}
    {#each people as { key, name, label, title, color, value, linked }, i (key)}
      <div class="node" {@attach register(nodes, key)}>
        <button
          type="button"
          class={[
            "person",
            linked && "linked",
            isFaded(key) && "faded",
            key === highlighted && "highlighted",
          ]}
          style:--color={color}
          style:--diameter={`${diameterOf(value, mostOfPerson) * scale}px`}
          aria-label={title}
          aria-pressed={pinned === key}
          {...pinning(key)}
          in:pop|global={{ delay: hasStarted ? 0 : 60 * i }}
        >
          <!-- Drawn by the style: a second text for its name otherwise -->
          <span class="face" data-initials={initials(name)}></span>
          {#if linked && Mark}
            <span class="mark" aria-hidden="true"><Mark class="size-full" /></span>
          {/if}
          <span class="person-label">{label}</span>
        </button>
      </div>
    {/each}
  </div>
  {#if corner}
    <div class="corner">{@render corner()}</div>
  {/if}
  {#if caption}
    <div class="caption">{@render caption(highlighted)}</div>
  {/if}
</div>

{#snippet about(
  label: string,
  parts: readonly ProgressPart[] | undefined,
  ghost = 0,
)}
  {#if parts}
    <ProgressRing {parts} {ghost} size={textScale < 1.05 ? "lg" : "xl"} />
  {/if}
  <span class="group-label">{label}</span>
{/snippet}

{#snippet stars(parity: 0 | 1)}
  {#each { length: 24 } as _, i (i)}
    <circle
      cx={`${((2 * i + parity) * 26.3 + 4) % 100}%`}
      cy={`${((2 * i + parity) * 35.9 + 5) % 100}%`}
      r={0.6 + (i % 3) * 0.4}
    />
  {/each}
{/snippet}

<style lang="postcss">
  @reference "../../theme.css";

  .constellation {
    @apply relative isolate flex min-h-0 flex-1 flex-col overflow-hidden border-t border-line-subtle bg-surface-panel;
    background-image: radial-gradient(
      ellipse at 50% 42%,
      color-mix(in oklab, var(--color-accent) 9%, transparent),
      transparent 68%
    );
  }

  .stage {
    @apply relative min-h-0 w-full flex-1 overflow-hidden;
  }

  .sky,
  .lines {
    @apply absolute inset-0 size-full;
  }
  .sky {
    @apply fill-content-muted opacity-50;
    animation: twinkle 5s ease-in-out infinite alternate;
  }
  .late {
    animation-delay: -5s;
  }
  .still .sky {
    animation-play-state: paused;
  }

  @keyframes twinkle {
    to {
      opacity: 0.15;
    }
  }

  .line {
    @apply transition-opacity duration-slow;
  }
  .curve {
    @apply fill-none stroke-(--color)/45;
    stroke-linecap: round;
  }
  .dashed {
    stroke-dasharray: 0.5 7;
  }
  .light {
    fill: var(--color);
  }
  .ghost {
    @apply fill-surface-panel;
    stroke: color-mix(in oklab, var(--color), var(--color-content-muted) 45%);
    stroke-width: 1.25;
  }

  /* As large as nothing: what's in it is centered on it */
  .node {
    @apply absolute top-0 left-0 flex size-0 items-center justify-center will-change-transform;
  }

  .person,
  .group {
    @apply focus-ring shrink-0 cursor-pointer transition-opacity duration-slow;
  }
  .faded {
    opacity: 0.18;
  }

  .group {
    @apply flex h-[calc(--spacing(9)*var(--text-scale))] items-center gap-2 rounded-full border border-line-strong bg-surface-raised px-[calc(--spacing(2.5)*var(--text-scale))] font-medium whitespace-nowrap text-content-strong shadow-md transition-[opacity,box-shadow,border-color];
    font-size: calc(var(--text-small) * var(--text-scale));
    line-height: 1.35;
    &.highlighted {
      border-color: var(--color-accent);
      box-shadow: 0 0 0 4px --alpha(var(--color-accent) / 25%);
    }
  }
  .group-label {
    @apply truncate;
  }

  .person {
    @apply relative size-(--diameter) rounded-full;
  }
  .face {
    @apply grid size-full place-items-center rounded-full border-2 border-dashed border-(--color) font-semibold text-(--color) transition-[box-shadow,width,height] duration-slow select-none;
    background-color: color-mix(
      in oklab,
      var(--color) 8%,
      var(--color-surface-raised)
    );
    font-size: calc(var(--diameter) * 0.3);
    &::before {
      content: attr(data-initials);
    }
    .linked & {
      border-style: solid;
    }
    .highlighted & {
      box-shadow: 0 0 0 4px --alpha(var(--color) / 30%);
    }
  }
  .mark {
    @apply absolute grid size-[calc(--spacing(4)*var(--scale))] place-items-center rounded-full bg-surface-panel p-0.5 text-content-strong;
    /* On the ring, at the bottom right */
    top: calc(85% - --spacing(2) * var(--scale));
    left: calc(85% - --spacing(2) * var(--scale));
    animation: mark 300ms var(--ease-spring);
  }
  @keyframes mark {
    from {
      scale: 0;
    }
  }
  .person-label {
    @apply absolute top-full left-1/2 mt-1 max-w-[calc(--spacing(24)*var(--scale))] -translate-x-1/2 truncate font-medium text-content-strong;
    font-size: calc(var(--text-small) * var(--text-scale));
    line-height: 1.35;
    /* Over the lines */
    text-shadow:
      0 0 3px var(--color-surface-panel),
      0 0 3px var(--color-surface-panel),
      0 0 6px var(--color-surface-panel);
  }

  .corner {
    @apply absolute top-3 left-4;
  }
  .caption {
    @apply flex min-h-12 shrink-0 items-center border-t border-line-subtle px-4 py-2.5;
  }
</style>
