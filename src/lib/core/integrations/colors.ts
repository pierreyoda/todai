import type { Hue } from "#shared/ui/props.ts";
import type { NotionColor } from "./types";

/** The hue that stands for one of Notion's colors: they have the same names, except for its default one. */
export const notionHue = (color: NotionColor): Hue =>
  color === "default" ? "gray" : color;
