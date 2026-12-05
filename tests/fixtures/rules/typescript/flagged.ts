interface User {
  role: string;
  ready?: boolean;
}

export function parse(text: string): User {
  const raw = JSON.parse(text) as any; // expect: any-cast
  const forced = raw as unknown as User; // expect: double-cast-through-unknown
  try {
    return forced;
  } catch (error) {} // expect: empty-catch
  return raw;
}

export function isAdmin(user: User): boolean {
  const ready = user.ready ? true : false; // expect: redundant-bool-ternary
  // expect-next: if-else-returns-bool
  if (user.role === "admin") {
    return true;
  } else {
    return false;
  }
}
