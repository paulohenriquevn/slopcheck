interface User {
  role: string;
  ready?: boolean;
}

function isUser(value: unknown): value is User {
  return typeof value === "object" && value !== null && "role" in value;
}

export function parse(text: string): User {
  const raw: unknown = JSON.parse(text);
  if (!isUser(raw)) {
    throw new Error("payload is not a user");
  }
  const narrowed = raw as User;
  const loose = raw as unknown;
  return loose === undefined ? narrowed : raw;
}

export function isAdmin(user: User): boolean {
  return user.role === "admin";
}
