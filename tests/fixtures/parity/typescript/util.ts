export type Reader = (path: string) => Promise<string>;

export function clamp(value: number, low: number, high: number): number {
  if (value < low) {
    return low;
  }
  if (value > high) {
    return high;
  }
  return value;
}

export const identity = <T>(value: T): T => value;

export namespace Flags {
  export function parse(raw: string): Record<string, boolean> {
    const flags: Record<string, boolean> = {};
    for (const part of raw.split(",")) {
      if (!part) {
        continue;
      }
      flags[part] = !part.startsWith("no-");
    }
    return flags;
  }
}
