/** Visible chrome label per docs/07 — never imply live quotes on demo plane. */
export function dataPlaneBadgeLabel(plane: string | undefined): string {
  const p = (plane ?? "demo").toLowerCase();
  if (p === "demo") return "DEMO";
  if (p === "sandbox") return "SANDBOX";
  if (p === "live") return "LIVE";
  return p.toUpperCase();
}
