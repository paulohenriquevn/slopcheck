export function Badge({ user }: { user: { role: string } }) {
  const admin = user.role === "admin";
  return <span>{admin ? "admin" : "user"}</span>;
}
