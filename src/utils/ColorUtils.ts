/** Hue (degrees), saturation and lightness (0 to 1) of a "#rrggbb" color. */
export function hexToHsl(hex: string): [number, number, number] {
    const [r, g, b] = [1, 3, 5].map(
        (i) => parseInt(hex.slice(i, i + 2), 16) / 255,
    );
    const max = Math.max(r, g, b);
    const min = Math.min(r, g, b);
    const l = (max + min) / 2;
    const d = max - min;
    if (d === 0) {
        return [0, 0, l];
    }
    const s = d / (1 - Math.abs(2 * l - 1));
    let h: number;
    if (max === r) {
        h = ((g - b) / d) % 6;
    } else if (max === g) {
        h = (b - r) / d + 2;
    } else {
        h = (r - g) / d + 4;
    }
    return [(h * 60 + 360) % 360, s, l];
}

/**
 * CSS color `t` (0 to 1) of the way from `from` to `to` ("#rrggbb"), interpolated in HSL: the hue
 * turns the shortest way round, so from yellow to red it goes through orange.
 */
export function mixHsl(from: string, to: string, t: number): string {
    const [h1, s1, l1] = hexToHsl(from);
    const [h2, s2, l2] = hexToHsl(to);
    const dh = ((h2 - h1 + 540) % 360) - 180;
    const h = (h1 + dh * t + 360) % 360;
    const s = s1 + (s2 - s1) * t;
    const l = l1 + (l2 - l1) * t;
    const round = (n: number) => Math.round(n * 10) / 10;
    return `hsl(${round(h)}, ${round(s * 100)}%, ${round(l * 100)}%)`;
}
