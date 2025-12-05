"use client";

import Link from "next/link";
import { useSearchParams } from "next/navigation";
import { FormEvent, useEffect, useState } from "react";
import { fetchNews, type NewsItem } from "@/lib/api";
import { dataPlaneBadgeLabel } from "@/lib/dataPlaneLabel";
import { useSession } from "@/lib/session";

export default function NewsPage() {
  const token = useSession((s) => s.token);
  const plane = useSession((s) => s.user?.data_plane ?? "demo");
  const searchParams = useSearchParams();
  const initialTicker = (searchParams.get("ticker") ?? "").trim().toUpperCase();
  const [items, setItems] = useState<NewsItem[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [ticker, setTicker] = useState(initialTicker);
  const [filter, setFilter] = useState(initialTicker);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  async function load(nextTicker?: string) {
    if (!token) return;
    setLoading(true);
    setError(null);
    try {
      const res = await fetchNews(token, {
        ticker: nextTicker?.trim() || undefined,
        limit: 50,
      });
      setItems(res.items);
      setNotice(res.notice);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load news");
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    const t = (searchParams.get("ticker") ?? "").trim().toUpperCase();
    setTicker(t);
    setFilter(t);
    load(t).catch(() => undefined);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [token, searchParams]);

  function onFilter(e: FormEvent) {
    e.preventDefault();
    const t = ticker.trim().toUpperCase();
    setFilter(t);
    load(t).catch(() => undefined);
  }

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">News</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {dataPlaneBadgeLabel(plane)}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          {notice ?? "Curated headlines for the terminal news shell."}
        </p>
      </header>

      <form onSubmit={onFilter} className="flex flex-wrap gap-2">
        <input
          value={ticker}
          onChange={(e) => setTicker(e.target.value)}
          placeholder="Filter ticker (e.g. AAPL)"
          aria-label="Filter by ticker"
          className="border border-terminal-border bg-terminal-panel px-3 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
        />
        <button type="submit" className="bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg">
          Filter
        </button>
        {filter ? (
          <button
            type="button"
            className="border border-terminal-border px-4 py-2 text-sm text-terminal-muted"
            onClick={() => {
              setTicker("");
              setFilter("");
              load().catch(() => undefined);
            }}
          >
            Clear
          </button>
        ) : null}
      </form>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}
      {loading ? <p className="text-sm text-terminal-muted">Loading…</p> : null}

      <ul className="space-y-3">
        {items.map((item) => (
          <li key={item.id} className="border border-terminal-border bg-terminal-panel px-4 py-3">
            <div className="flex flex-wrap items-baseline justify-between gap-2">
              <h2 className="text-base font-semibold text-terminal-text">{item.headline}</h2>
              <time className="font-mono text-[11px] text-terminal-muted" dateTime={item.published_at}>
                {new Date(item.published_at).toLocaleString()}
              </time>
            </div>
            <p className="mt-1 text-sm text-terminal-muted">{item.summary}</p>
            <div className="mt-2 flex flex-wrap items-center gap-2 text-xs text-terminal-muted">
              <span className="font-mono uppercase tracking-wide">{item.source}</span>
              {item.tickers.map((t) => (
                <Link
                  key={t}
                  href={`/terminal/companies/${encodeURIComponent(t)}`}
                  className="font-mono text-terminal-accent hover:underline"
                >
                  {t}
                </Link>
              ))}
              {item.url ? (
                <a
                  href={item.url}
                  target="_blank"
                  rel="noreferrer"
                  className="text-terminal-muted underline decoration-terminal-border hover:text-terminal-text"
                >
                  source link
                </a>
              ) : null}
            </div>
          </li>
        ))}
      </ul>

      {!loading && items.length === 0 && !error ? (
        <p className="border border-terminal-border bg-terminal-panel px-4 py-6 text-sm text-terminal-muted">
          No headlines for this filter. Live orgs never receive silent demo news.
        </p>
      ) : null}
    </div>
  );
}
