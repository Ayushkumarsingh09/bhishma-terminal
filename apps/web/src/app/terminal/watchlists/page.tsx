"use client";

import Link from "next/link";
import { FormEvent, useEffect, useMemo, useState } from "react";
import {
  createWatchlist,
  fetchWatchlist,
  listWatchlists,
  type WatchlistItem,
  type WatchlistSummary,
} from "@/lib/api";
import { useQuoteStream } from "@/hooks/useQuoteStream";
import { useSession } from "@/lib/session";

export default function WatchlistsPage() {
  const token = useSession((s) => s.token);
  const [lists, setLists] = useState<WatchlistSummary[]>([]);
  const [activeId, setActiveId] = useState<string | null>(null);
  const [items, setItems] = useState<WatchlistItem[]>([]);
  const [name, setName] = useState("Primary");
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const tickers = useMemo(() => items.map((i) => i.ticker), [items]);
  const { quotes: liveQuotes, connected, notice: streamNotice } = useQuoteStream(token, tickers);

  async function refreshLists(selectId?: string) {
    if (!token) return;
    const data = await listWatchlists(token);
    setLists(data);
    const next = selectId ?? activeId ?? data[0]?.id ?? null;
    setActiveId(next);
    if (next) {
      const detail = await fetchWatchlist(token, next);
      setItems(detail.items);
      setNotice(detail.notice ?? null);
    } else {
      setItems([]);
    }
  }

  useEffect(() => {
    if (!token) return;
    refreshLists().catch((err) => setError(err instanceof Error ? err.message : "Failed to load"));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [token]);

  async function onCreate(e: FormEvent) {
    e.preventDefault();
    if (!token) return;
    setError(null);
    try {
      const created = await createWatchlist(token, name.trim() || "Watchlist");
      await refreshLists(created.id);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Create failed");
    }
  }

  async function onSelect(id: string) {
    if (!token) return;
    setActiveId(id);
    setError(null);
    try {
      const detail = await fetchWatchlist(token, id);
      setItems(detail.items);
      setNotice(detail.notice ?? null);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Load failed");
    }
  }

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Watchlists</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            Demo
          </span>
          <span className="font-mono text-[10px] uppercase tracking-wide text-terminal-muted">
            {connected ? "stream live" : "stream idle"}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          {streamNotice ?? notice ?? "Organize demo tickers. Simulated ticks update last/chg."}
        </p>
      </header>

      <form onSubmit={onCreate} className="flex flex-wrap gap-2">
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          aria-label="New watchlist name"
          className="border border-terminal-border bg-terminal-panel px-3 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
        />
        <button type="submit" className="bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg">
          Create
        </button>
      </form>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      <div className="grid gap-4 md:grid-cols-[220px_1fr]">
        <ul className="border border-terminal-border bg-terminal-panel">
          {lists.map((list) => (
            <li key={list.id}>
              <button
                type="button"
                onClick={() => onSelect(list.id)}
                className={`flex w-full items-center justify-between px-3 py-2 text-left text-sm ${
                  activeId === list.id ? "bg-terminal-bg text-terminal-accent" : "hover:bg-terminal-bg"
                }`}
              >
                <span>{list.name}</span>
                <span className="font-mono text-xs text-terminal-muted">{list.item_count}</span>
              </button>
            </li>
          ))}
          {lists.length === 0 ? (
            <li className="px-3 py-4 text-sm text-terminal-muted">No watchlists yet.</li>
          ) : null}
        </ul>

        <section className="border border-terminal-border bg-terminal-panel">
          <table className="w-full text-left text-sm">
            <thead className="font-mono text-[11px] uppercase tracking-wide text-terminal-muted">
              <tr>
                <th className="px-3 py-2">Ticker</th>
                <th className="px-3 py-2">Name</th>
                <th className="px-3 py-2 text-right">Last</th>
                <th className="px-3 py-2 text-right">Chg %</th>
              </tr>
            </thead>
            <tbody>
              {items.map((item) => {
                const tick = liveQuotes[item.ticker.toUpperCase()];
                const last = tick?.last_price ?? item.last_price;
                const chgStr = tick?.change_pct ?? item.change_pct;
                const chg = Number(chgStr ?? 0);
                const up = chg >= 0;
                return (
                  <tr key={item.instrument_id} className="border-t border-terminal-border/70">
                    <td className="px-3 py-2 font-mono text-terminal-accent">
                      <Link href={`/terminal/companies/${item.ticker}`}>{item.ticker}</Link>
                    </td>
                    <td className="px-3 py-2 text-terminal-muted">{item.name}</td>
                    <td className="tabular px-3 py-2 text-right font-mono">{last ?? "—"}</td>
                    <td
                      className={`tabular px-3 py-2 text-right font-mono ${up ? "text-terminal-up" : "text-terminal-down"}`}
                    >
                      {chgStr ?? "—"}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
          {items.length === 0 ? (
            <p className="px-3 py-6 text-sm text-terminal-muted">
              Empty list. Open a company profile and use “Add to watchlist”.
            </p>
          ) : null}
        </section>
      </div>
    </div>
  );
}
