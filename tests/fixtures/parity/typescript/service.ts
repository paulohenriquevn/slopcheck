// Service fixture for the parity corpus.
import type { Reader } from "./util";

export interface User {
  id: number;
  name: string;
  tags?: string[];
}

export type Result<T> =
  | { ok: true; value: T }
  | { ok: false; error: string };

export enum Level {
  Low = 1,
  High,
}

/* A block comment
   over two lines */
export abstract class Repository<T extends { id: number }> {
  protected items: Map<number, T> = new Map();

  abstract validate(item: T): boolean;

  save(item: T): Result<T> {
    if (!this.validate(item)) {
      return { ok: false, error: "invalid" };
    }
    this.items.set(item.id, item);
    return { ok: true, value: item };
  }

  find(id: number): T | undefined {
    return this.items.get(id);
  }

  findMany(ids: number[]): T[] {
    const found: T[] = [];
    for (const id of ids) {
      const item = this.items.get(id);
      if (item !== undefined) {
        found.push(item);
      }
    }
    return found;
  }
}

export class UserRepository extends Repository<User> {
  validate(user: User): boolean {
    return user.id > 0 && user.name.length > 0;
  }

  rank(user: User, level: Level): number {
    let score = 0;
    if (user.tags && user.tags.length > 0) {
      score += user.tags.length;
    } else if (user.name.startsWith("a") || user.name.startsWith("b")) {
      score += 1;
    }
    switch (level) {
      case Level.Low:
        score -= 1;
        break;
      case Level.High:
        score += 10;
        break;
    }
    for (const tag of user.tags ?? []) {
      score += tag === "admin" ? 5 : 0;
      if (tag === "banned") {
        return 0;
      }
    }
    while (score > 100) {
      score /= 2;
    }
    try {
      return Math.round(score);
    } catch {
      return -1;
    }
  }
}

export function format(value: string): string;
export function format(value: number): string;
export function format(value: string | number): string {
  return typeof value === "string" ? value : value.toFixed(2);
}

export const readAll = async (reader: Reader, paths: string[]): Promise<string[]> => {
  const out: string[] = [];
  for (const path of paths) {
    const text = await reader(path);
    if (text) {
      out.push(text);
    }
  }
  return out;
};

export const readSome = async (source: Reader, files: string[]): Promise<string[]> => {
  const result: string[] = [];
  for (const file of files) {
    const body = await source(file);
    if (body) {
      result.push(body);
    }
  }
  return result;
};
