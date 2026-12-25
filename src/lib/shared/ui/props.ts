import type { Component, Snippet } from "svelte";
import type { ClassValue } from "svelte/elements";

/** The values that the props of the shared components have in common: see the catalog, in README.md. */

export type Size = "xs" | "sm" | "md" | "lg";

/** What a color means. */
export const TONES = [
  "neutral",
  "accent",
  "info",
  "success",
  "warning",
  "danger",
] as const;
export type Tone = (typeof TONES)[number];

/** A category without a meaning, e.g. a color chosen in another tool, or a person: in place of a tone. */
export const HUES = [
  "gray",
  "brown",
  "orange",
  "yellow",
  "green",
  "blue",
  "purple",
  "pink",
  "red",
  "rose",
  "ochre",
  "lime",
  "teal",
  "indigo",
  "orchid",
] as const;
export type Hue = (typeof HUES)[number];

/** A distance: 0, 4, 8, 12, 16 and 24px. */
export type Space = "none" | "xs" | "sm" | "md" | "lg" | "xl";

/** An icon of `icons/`, or the logo of a domain: a component drawing an `<svg>` in the color of its text. */
export type IconComponent = Component<{ class?: ClassValue }>;

/** A plain text, or some markup in its place. */
export type Content = string | Snippet;

const TONE_COLORS: Record<Tone, string> = {
  neutral: "var(--color-content-muted)",
  accent: "var(--color-accent)",
  info: "var(--color-info)",
  success: "var(--color-success)",
  warning: "var(--color-warning)",
  danger: "var(--color-danger)",
};

const HUE_COLORS: Record<Hue, string> = {
  gray: "var(--color-hue-gray)",
  brown: "var(--color-hue-brown)",
  orange: "var(--color-hue-orange)",
  yellow: "var(--color-hue-yellow)",
  green: "var(--color-hue-green)",
  blue: "var(--color-hue-blue)",
  purple: "var(--color-hue-purple)",
  pink: "var(--color-hue-pink)",
  red: "var(--color-hue-red)",
  rose: "var(--color-hue-rose)",
  ochre: "var(--color-hue-ochre)",
  lime: "var(--color-hue-lime)",
  teal: "var(--color-hue-teal)",
  indigo: "var(--color-hue-indigo)",
  orchid: "var(--color-hue-orchid)",
};

/**
 * The CSS color that these props ask for, to give to a style as a custom property. `color` comes from the user's data
 * (e.g. a tag's color): it wins over `hue`, then `tone`.
 */
export const colorOf = ({
  tone = "neutral",
  hue,
  color,
}: {
  tone?: Tone;
  hue?: Hue;
  color?: string | null;
}): string => color ?? (hue ? HUE_COLORS[hue] : TONE_COLORS[tone]);
