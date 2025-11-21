"use client";

import Link from "next/link";
import { useSearchParams } from "next/navigation";
import { FormEvent, useEffect, useState } from "react";
import { fetchFilings, type Filing } from "@/lib/api";
import { dataPlaneBadgeLabel } from "@/lib/dataPlaneLabel";
import { useSession } from "@/lib/session";

export default function FilingsPage() {
  const token = useSession((s) => s.token);
  const plane = useSession((s) => s.user?.data_plane ?? "demo");
  const searchParams = useSearchParams();
  const initialTicker = (searchParams.get("ticker") ?? "").trim().toUpperCase();
  const [ticker, setTicker] = useState(initialTicker);
  const [form, setForm] = useState("");
  const [items, setItems] = useState<Filing[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function load(nextTicker?: string, nextForm?: string) {
    if (!token) return;
    setError(null);
    try {
      const res = await fetchFilings(token, {
        ticker: nextTicker?.trim() || undefined,
        form: nextForm?.trim() || undefined,
      });
      setItems(res.filings);
      setNotice(res.notice);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load filings");
    }
  }

  useEffect(() => {
    const t = (searchParams.get("ticker") ?? "").trim().toUpperCase();
    setTicker(t);
    load(t, form).catch(() => undefined);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [token, searchParams]);

  function onSubmit(e: FormEvent) {
    e.preventDefault();
    load(ticker.toUpperCase(), form.toUpperCase()).catch(() => undefined);
  }

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Filings</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {dataPlaneBadgeLabel(plane)}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          {notice ?? "SEC filing metadata shell (M3)."}
        </p>
      </header>

      <form onSubmit={onSubmit} className="flex flex-wrap gap-2">
        <input
          value={ticker}
          onChange={(e) => setTicker(e.target.value)}
          placeholder="Ticker"
          aria-label="Filter ticker"
          className="border border-terminal-border bg-terminal-panel px-3 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
        />
        <input
          value={form}
          onChange={(e) => setForm(e.target.value)}
          placeholder="Form (10-K)"
          aria-label="Filter form type"
          className="border border-terminal-border bg-terminal-panel px-3 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
        />
        <button type="submit" className="bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg">
          Filter
        </button>
      </form>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      <section className="border border-terminal-border bg-terminal-panel">
        <table className="w-full text-left text-sm">
          <thead className="font-mono text-[11px] uppercase tracking-wide text-terminal-muted">
            <tr>
              <th className="px-3 py-2">Date</th>
              <th className="px-3 py-2">Form</th>
              <th className="px-3 py-2">Ticker</th>
              <th className="px-3 py-2">Title</th>
              <th className="px-3 py-2">Source</th>
            </tr>
          </thead>
          <tbody>
            {items.map((f) => (
              <tr key={f.id} className="border-t border-terminal-border/70">
                <td className="px-3 py-2 font-mono text-xs">{f.filing_date}</td>
                <td className="px-3 py-2 font-mono">{f.form_type}</td>
                <td className="px-3 py-2 font-mono text-terminal-accent">
                  {f.ticker ? (
                    <Link href={`/terminal/companies/${encodeURIComponent(f.ticker)}`}>{f.ticker}</Link>
                  ) : (
                    "—"
                  )}
                </td>
                <td className="px-3 py-2 text-terminal-muted">{f.title || f.accession_number}</td>
                <td className="px-3 py-2 font-mono text-xs text-terminal-muted">{f.source}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {items.length === 0 ? (
          <p className="px-3 py-6 text-sm text-terminal-muted">No filings for this filter.</p>
        ) : null}
      </section>
    </div>
  );
}
