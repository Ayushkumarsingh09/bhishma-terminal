import Link from "next/link";
import type { QuoteCard } from "@/lib/api";
import { dataPlaneBadgeLabel } from "@/lib/dataPlaneLabel";

export function QuoteTable({
  title,
  rows,
  dataPlane = "demo",
}: {
  title: string;
  rows: QuoteCard[];
  dataPlane?: string;
}) {
  return (
    <section className="border border-terminal-border bg-terminal-panel">
      <header className="flex items-center justify-between border-b border-terminal-border px-3 py-2">
        <h2 className="text-sm font-semibold tracking-wide">{title}</h2>
        <span className="font-mono text-[10px] uppercase tracking-wider text-terminal-warn">
          {dataPlaneBadgeLabel(dataPlane)}
        </span>
      </header>
      <div className="overflow-x-auto">
        <table className="w-full text-left text-sm">
          <thead className="font-mono text-[11px] uppercase tracking-wide text-terminal-muted">
            <tr>
              <th className="px-3 py-2">Ticker</th>
              <th className="px-3 py-2">Name</th>
              <th className="px-3 py-2 text-right">Last</th>
              <th className="px-3 py-2 text-right">Chg %</th>
              <th className="px-3 py-2 text-right">Volume</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => {
              const chg = Number(row.change_pct);
              const up = chg >= 0;
              return (
                <tr key={row.ticker} className="border-t border-terminal-border/70">
                  <td className="px-3 py-2 font-mono text-terminal-accent">
                    <Link href={`/terminal/companies/${encodeURIComponent(row.ticker)}`}>{row.ticker}</Link>
                  </td>
                  <td className="px-3 py-2 text-terminal-muted">{row.name}</td>
                  <td className="tabular px-3 py-2 text-right font-mono">{row.last_price}</td>
                  <td
                    className={`tabular px-3 py-2 text-right font-mono ${up ? "text-terminal-up" : "text-terminal-down"}`}
                  >
                    {up ? "+" : ""}
                    {row.change_pct}
                  </td>
                  <td className="tabular px-3 py-2 text-right font-mono text-terminal-muted">
                    {row.volume.toLocaleString()}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </section>
  );
}
