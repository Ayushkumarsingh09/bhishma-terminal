"use client";

import Link from "next/link";
import { FormEvent, useEffect, useState } from "react";
import { screenCompanies, type ScreenHit } from "@/lib/api";
import { dataPlaneBadgeLabel } from "@/lib/dataPlaneLabel";
import { useSession } from "@/lib/session";

export default function ScreenPage() {
  const token = useSession((s) => s.token);
  const plane = useSession((s) => s.user?.data_plane ?? "demo");
  const [sector, setSector] = useState("Technology");
  const [minRevenue, setMinRevenue] = useState("100000");
  const [results, setResults] = useState<ScreenHit[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function run(nextSector?: string, nextMin?: string) {
    if (!token) return;
    setError(null);
    try {
      const res = await screenCompanies(token, {
        sector: nextSector?.trim() || undefined,
        min_revenue: nextMin?.trim() || undefined,
      });
      setResults(res.results);
      setNotice(res.notice);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Screen failed");
    }
  }

  useEffect(() => {
    run(sector, minRevenue).catch(() => undefined);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [token]);

  function onSubmit(e: FormEvent) {
    e.preventDefault();
    run(sector, minRevenue).catch(() => undefined);
  }

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Screener</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {dataPlaneBadgeLabel(plane)}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">{notice ?? "Filter the demo statement universe."}</p>
      </header>

      <form onSubmit={onSubmit} className="flex flex-wrap gap-2">
        <input
          value={sector}
          onChange={(e) => setSector(e.target.value)}
          aria-label="Sector contains"
          placeholder="Sector"
          className="border border-terminal-border bg-terminal-panel px-3 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
        />
        <input
          value={minRevenue}
          onChange={(e) => setMinRevenue(e.target.value)}
          aria-label="Minimum revenue millions"
          placeholder="Min revenue (mm)"
          className="border border-terminal-border bg-terminal-panel px-3 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
        />
        <button type="submit" className="bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg">
          Run
        </button>
      </form>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      <section className="border border-terminal-border bg-terminal-panel">
        <table className="w-full text-left text-sm">
          <thead className="font-mono text-[11px] uppercase tracking-wide text-terminal-muted">
            <tr>
              <th className="px-3 py-2">Ticker</th>
              <th className="px-3 py-2">Name</th>
              <th className="px-3 py-2">Sector</th>
              <th className="px-3 py-2 text-right">Revenue</th>
              <th className="px-3 py-2 text-right">Net income</th>
            </tr>
          </thead>
          <tbody>
            {results.map((r) => (
              <tr key={r.ticker} className="border-t border-terminal-border/70">
                <td className="px-3 py-2 font-mono text-terminal-accent">
                  <Link href={`/terminal/companies/${encodeURIComponent(r.ticker)}`}>{r.ticker}</Link>
                </td>
                <td className="px-3 py-2 text-terminal-muted">{r.name}</td>
                <td className="px-3 py-2">{r.sector}</td>
                <td className="tabular px-3 py-2 text-right font-mono">{r.revenue ?? "—"}</td>
                <td className="tabular px-3 py-2 text-right font-mono">{r.net_income ?? "—"}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {results.length === 0 ? (
          <p className="px-3 py-6 text-sm text-terminal-muted">No matches.</p>
        ) : null}
      </section>
    </div>
  );
}
