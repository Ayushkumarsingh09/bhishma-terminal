"use client";

import { useEffect, useMemo, useState } from "react";
import { DashboardErrorBoundary } from "@/components/DashboardErrorBoundary";
import { QuoteTable } from "@/components/QuoteTable";
import { fetchDashboard, type DashboardOverview, type QuoteCard } from "@/lib/api";
import { mergeQuoteCard, useQuoteStream } from "@/hooks/useQuoteStream";
import { useSession } from "@/lib/session";

function dashboardIsEmpty(data: DashboardOverview): boolean {
  return (
    data.indices.length === 0 &&
    data.watchlist_preview.length === 0 &&
    data.top_gainers.length === 0 &&
    data.top_losers.length === 0
  );
}

function applyLive(rows: QuoteCard[], live: ReturnType<typeof useQuoteStream>["quotes"]): QuoteCard[] {
  return rows.map((row) => mergeQuoteCard(row, live));
}

export default function DashboardPage() {
  const token = useSession((s) => s.token);
  const [data, setData] = useState<DashboardOverview | null>(null);
  const [error, setError] = useState<string | null>(null);

  const streamTickers = useMemo(() => {
    if (!data) return [];
    return [
      ...data.indices,
      ...data.watchlist_preview,
      ...data.top_gainers,
      ...data.top_losers,
    ].map((r) => r.ticker);
  }, [data]);

  const { quotes: live, connected, notice: streamNotice } = useQuoteStream(token, streamTickers);

  useEffect(() => {
    if (!token) return;
    let cancelled = false;
    (async () => {
      try {
        const overview = await fetchDashboard(token);
        if (!cancelled) setData(overview);
      } catch (err) {
        if (!cancelled) setError(err instanceof Error ? err.message : "Failed to load dashboard");
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [token]);

  return (
    <DashboardErrorBoundary>
      <div className="space-y-4">
        <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
          <div className="flex flex-wrap items-center gap-3">
            <h1 className="font-display text-2xl font-semibold tracking-tight">Market Overview</h1>
            <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
              DEMO
            </span>
            <span className="font-mono text-[10px] uppercase tracking-wide text-terminal-muted">
              {connected ? "simulated ticks" : "quotes static"}
            </span>
          </div>
          <p className="mt-1 text-sm text-terminal-muted">
            {streamNotice ?? data?.notice ?? "Loading curated demo corpus…"}
          </p>
          {data ? (
            <p className="mt-1 font-mono text-xs text-terminal-muted">
              As of {new Date(data.as_of).toLocaleString()}
            </p>
          ) : null}
        </header>

        {error ? (
          <div role="alert" className="border border-terminal-down/40 bg-terminal-down/10 px-4 py-4">
            <p className="font-display text-sm font-semibold text-terminal-text">Could not load overview</p>
            <p className="mt-1 text-sm text-terminal-down">{error}</p>
            <p className="mt-2 text-xs text-terminal-muted">
              Ensure the platform API is running. Dashboard widgets use the demo data plane only.
            </p>
          </div>
        ) : null}

        {!data && !error ? (
          <div className="grid gap-4 md:grid-cols-2" aria-busy="true" aria-label="Loading dashboard widgets">
            {[0, 1, 2, 3].map((i) => (
              <div key={i} className="h-48 animate-pulse border border-terminal-border bg-terminal-panel/60" />
            ))}
          </div>
        ) : null}

        {data && dashboardIsEmpty(data) ? (
          <div className="border border-terminal-border bg-terminal-panel px-4 py-8 text-center">
            <p className="font-display text-lg font-semibold text-terminal-text">No demo widgets yet</p>
            <p className="mx-auto mt-2 max-w-md text-sm text-terminal-muted">
              The overview API returned an empty demo corpus. Seed data may not be loaded — check platform
              migrations and demo adapters.
            </p>
          </div>
        ) : null}

        {data && !dashboardIsEmpty(data) ? (
          <div className="grid gap-4 xl:grid-cols-2">
            <QuoteTable
              title="Indices / Leaders"
              rows={applyLive(data.indices, live)}
              dataPlane={data.data_plane}
            />
            <QuoteTable
              title="Watchlist Preview"
              rows={applyLive(data.watchlist_preview, live)}
              dataPlane={data.data_plane}
            />
            <QuoteTable
              title="Top Gainers"
              rows={applyLive(data.top_gainers, live)}
              dataPlane={data.data_plane}
            />
            <QuoteTable
              title="Top Losers"
              rows={applyLive(data.top_losers, live)}
              dataPlane={data.data_plane}
            />
          </div>
        ) : null}
      </div>
    </DashboardErrorBoundary>
  );
}
