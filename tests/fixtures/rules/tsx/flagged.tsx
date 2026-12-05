export function Badge({ user }: { user: { role: string; props: unknown } }) {
  const props = user.props as any; // expect: any-cast
  const admin = user.role === "admin" ? true : false; // expect: redundant-bool-ternary
  return <span {...props}>{admin ? "admin" : "user"}</span>;
}
