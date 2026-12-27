/** The colors of `theme.css`, and their contrast in each theme. */

export const THEMES = ["dark", "light"] as const;
export type Theme = (typeof THEMES)[number];

/** Gamma-encoded sRGB, as browsers blend it: each from 0 to 1. */
type Rgba = readonly [red: number, green: number, blue: number, alpha: number];

export const toRgba = (value: string): Rgba | undefined => {
  const match = value.match(
    /^oklch\(([\d.]+)% ([\d.]+) ([\d.]+)(?: \/ ([\d.]+)%)?\)$/,
  );
  if (!match) return undefined;
  const [l, c, h, alpha = "100"] = match.slice(1);
  const chroma = Number(c);
  const hue = (Number(h) * Math.PI) / 180;
  const L = Number(l) / 100;
  const a = chroma * Math.cos(hue);
  const b = chroma * Math.sin(hue);
  const long = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const medium = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const short = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
  const encode = (linear: number) => {
    const x = Math.min(1, Math.max(0, linear));
    return x <= 0.0031308 ? 12.92 * x : 1.055 * x ** (1 / 2.4) - 0.055;
  };
  return [
    encode(4.0767416621 * long - 3.3077115913 * medium + 0.2309699292 * short),
    encode(-1.2684380046 * long + 2.6097574011 * medium - 0.3413193965 * short),
    encode(-0.0041960863 * long - 0.7034186147 * medium + 1.707614701 * short),
    Number(alpha) / 100,
  ];
};

/** The color tokens declared in each theme, by name (e.g. `accent`). */
export const readTokens = (css: string): Record<Theme, Map<string, string>> => {
  const declared = (block: string | undefined) =>
    new Map(
      [...(block ?? "").matchAll(/--color-([a-z-]+):\s*([^;]+);/g)].map(
        ([, name, value]) => [name, value.replace(/\s+/g, " ")] as const,
      ),
    );
  return {
    dark: declared(css.match(/@theme static \{([\s\S]*?)\n\}/)?.[1]),
    light: declared(
      css.match(/:root\[data-theme="light"\] \{([\s\S]*?)\n {2}\}/)?.[1],
    ),
  };
};

/**
 * The relative luminance and the contrast ratio, as WCAG 2.2 defines them:
 * https://www.w3.org/TR/WCAG22/#dfn-relative-luminance and https://www.w3.org/TR/WCAG22/#dfn-contrast-ratio.
 */
const luminance = ([red, green, blue]: Rgba): number => {
  const linear = (x: number) =>
    x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
  return 0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue);
};
const ratio = (a: Rgba, b: Rgba): number => {
  const [dark, light] = [luminance(a), luminance(b)].sort((x, y) => x - y);
  return (light + 0.05) / (dark + 0.05);
};

const over = (top: Rgba, below: Rgba): Rgba => {
  const [, , , alpha] = top;
  const blend = (i: 0 | 1 | 2) => top[i] * alpha + below[i] * (1 - alpha);
  return [blend(0), blend(1), blend(2), 1];
};

/**
 * Of a token on the ones it's shown on: from the surface up, e.g. `["surface-raised", "danger/10"]` for a tint at 10%.
 */
export const contrast = (
  tokens: ReadonlyMap<string, string>,
  foreground: string,
  layers: readonly string[],
): number => {
  const read = (layer: string): Rgba => {
    const [name, opacity] = layer.split("/");
    const color = toRgba(tokens.get(name) ?? "");
    if (!color) throw new Error(`"${name}" isn't a color token in oklch()`);
    const [red, green, blue, alpha] = color;
    return [red, green, blue, opacity ? Number(opacity) / 100 : alpha];
  };
  const background = layers.map(read).reduce((below, top) => over(top, below));
  return ratio(over(read(foreground), background), background);
};
