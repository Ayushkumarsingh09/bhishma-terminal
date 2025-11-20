"use client";

import Link from "next/link";
import { useEffect, useMemo, useState } from "react";
import { QuoteTable } from "@/components/QuoteTable";
import { fetchMarketQuotes, type MarketQuote, type QuoteCard } from "@/lib/api";
import { dataPlaneBadgeLabel } from "@/lib/dataPlaneLabel";
import { mergeQuoteCard, useQuoteStream } from "@/hooks/useQuoteStream";
import { useSession } from "@/lib/session";

function toCard(q: MarketQuote): QuoteCard {
  return {
    ticker: q.ticker,
    name: q.name,
    last_price: q.last_price,
    change_pct: q.change_pct,
    volume: q.volume,
  };
}

export default function MarketsPage() {
  const token = useSession((s) => s.token);
  const plane = useSession((s) => s.user?.data_plane ?? "demo");
  const [quotes, setQuotes] = useState<QuoteCard[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [source, setSource] = useState<string>("");
  const [error, setError] = useState<string | null>(null);

  const tickers = useMemo(() => quotes.map((q) => q.ticker), [quotes]);
  const streamEnabled = plane === "demo" || plane === "sandbox";
  const { quotes: live, connected, notice: streamNotice } = useQuoteStream(
    streamEnabled ? token : null,
    tickers,
  );

  useEffect(() => {
    if (!token) return;
    let cancelled = false;
    (async () => {
      try {
        const res = await fetchMarketQuotes(token);
        if (cancelled) return;
        setQuotes(res.quotes.map(toCard));
        setNotice(res.notice);
        setSource(res.source);
        setError(null);
      } catch (err) {
        if (!cancelled) setError(err instanceof Error ? err.message : "Failed to load quotes");
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [token]);

  const rows = quotes.map((row) => mergeQuoteCard(row, live));
  const badge = dataPlaneBadgeLabel(plane);

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Markets</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {badge}
          </span>
          {streamEnabled ? (
            <span className="font-mono text-[10px] uppercase tracking-wide text-terminal-muted">
              {connected ? "stream live" : "stream idle"}
            </span>
          ) : null}
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          {streamNotice ?? notice ?? "Quotes for the current organization data plane."}
        </p>
        {source ? (
          <p className="mt-1 font-mono text-xs text-terminal-muted">source={source}</p>
        ) : null}
      </header>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      {rows.length > 0 ? (
        <QuoteTable title="Universe quotes" rows={rows} dataPlane={plane} />
      ) : !error ? (
        <section className="border border-terminal-border bg-terminal-panel p-6 text-sm text-terminal-muted">
          No quotes for this plane. Live orgs never receive silent seed data. Use{" "}
          <Link href="/login" className="text-terminal-accent hover:underline">
            sandbox@bhishma.local
          </Link>{" "}
          for delayed sandbox quotes, or demo@bhishma.local for DEMO.
        </section>
      ) : null}
    </div>
  );
}
