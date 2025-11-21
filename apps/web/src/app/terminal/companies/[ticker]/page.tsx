"use client";

import Link from "next/link";
import { useParams } from "next/navigation";
import { useEffect, useMemo, useState } from "react";
import { PriceChart } from "@/components/PriceChart";
import { WatchlistAddButton } from "@/components/WatchlistAddButton";
import {
  fetchCompany,
  fetchCompanyHistory,
  fetchCompanyStatements,
  statementsExportUrl,
  type CompanyProfile,
  type HistoryRange,
  type OhlcBar,
  type StatementFact,
} from "@/lib/api";
import { dataPlaneBadgeLabel } from "@/lib/dataPlaneLabel";
import { useSession } from "@/lib/session";

const RANGES: HistoryRange[] = ["1M", "3M", "6M", "1Y", "5Y"];

function formatChange(changePct: string | undefined): string | null {
  if (changePct === undefined || changePct === "") return null;
  const n = Number(changePct);
  if (Number.isNaN(n)) return changePct;
  const sign = n >= 0 ? "+" : "";
  return `${sign}${changePct}%`;
}

export default function CompanyProfilePage() {
  const params = useParams<{ ticker: string }>();
  const ticker = decodeURIComponent(params.ticker ?? "").toUpperCase();
  const token = useSession((s) => s.token);
  const userPlane = useSession((s) => s.user?.data_plane);

  const [profile, setProfile] = useState<CompanyProfile | null>(null);
  const [bars, setBars] = useState<OhlcBar[]>([]);
  const [range, setRange] = useState<HistoryRange>("1Y");
  const [error, setError] = useState<string | null>(null);
  const [historyError, setHistoryError] = useState<string | null>(null);
  const [loadingProfile, setLoadingProfile] = useState(true);
  const [loadingHistory, setLoadingHistory] = useState(true);
  const [facts, setFacts] = useState<StatementFact[]>([]);
  const [factsNotice, setFactsNotice] = useState<string | null>(null);

  useEffect(() => {
    if (!token || !ticker) return;
    let cancelled = false;
    setLoadingProfile(true);
    setError(null);
    (async () => {
      try {
        const data = await fetchCompany(token, ticker);
        if (!cancelled) setProfile(data);
        try {
          const stmts = await fetchCompanyStatements(token, ticker);
          if (!cancelled) {
            setFacts(stmts.facts);
            setFactsNotice(stmts.notice);
          }
        } catch {
          if (!cancelled) {
            setFacts([]);
            setFactsNotice(null);
          }
        }
      } catch (err) {
        if (!cancelled) setError(err instanceof Error ? err.message : "Failed to load company");
      } finally {
        if (!cancelled) setLoadingProfile(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [token, ticker]);

  useEffect(() => {
    if (!token || !ticker) return;
    let cancelled = false;
    setLoadingHistory(true);
    setHistoryError(null);
    (async () => {
      try {
        const data = await fetchCompanyHistory(token, ticker, range);
        if (!cancelled) setBars(data);
      } catch (err) {
        if (!cancelled) {
          setBars([]);
          setHistoryError(err instanceof Error ? err.message : "Failed to load price history");
        }
      } finally {
        if (!cancelled) setLoadingHistory(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [token, ticker, range]);

  const planeLabel = dataPlaneBadgeLabel(profile?.data_plane ?? userPlane);
  const exchange = profile?.exchange ?? profile?.exchange_mic;
  const change = formatChange(profile?.quote?.change_pct);
  const changeNum = profile?.quote?.change_pct !== undefined ? Number(profile.quote.change_pct) : null;
  const changeUp = changeNum !== null && !Number.isNaN(changeNum) ? changeNum >= 0 : null;

  const chartLabel = useMemo(
    () => `${ticker} demo price chart, ${range} range, ${bars.length} sessions`,
    [ticker, range, bars.length],
  );

  return (
    <div className="space-y-4">
      <nav aria-label="Breadcrumb" className="font-mono text-xs text-terminal-muted">
        <Link href="/terminal/companies" className="hover:text-terminal-accent">
          Companies
        </Link>
        <span aria-hidden="true"> / </span>
        <span className="text-terminal-text">{ticker || "—"}</span>
      </nav>

      {loadingProfile && !profile && !error ? (
        <p className="text-sm text-terminal-muted" role="status">
          Loading company profile…
        </p>
      ) : null}

      {error ? (
        <section
          className="border border-terminal-down/40 bg-terminal-panel p-4"
          role="alert"
          aria-live="assertive"
        >
          <h1 className="font-mono text-lg text-terminal-accent">{ticker}</h1>
          <p className="mt-2 text-sm text-terminal-down">{error}</p>
          <p className="mt-2 text-xs text-terminal-muted">
            Curated demo corpus only — not a live exchange feed.
          </p>
        </section>
      ) : null}

      {profile ? (
        <header className="border border-terminal-border bg-terminal-panel px-4 py-4">
          <div className="flex flex-wrap items-start justify-between gap-4">
            <div className="min-w-0 space-y-2">
              <div className="flex flex-wrap items-center gap-2">
                <span
                  className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-wide text-terminal-warn"
                  title="Figures from the curated demo data plane"
                >
                  {planeLabel}
                </span>
                {profile.as_of ? (
                  <span className="font-mono text-[10px] text-terminal-muted">As of {profile.as_of}</span>
                ) : null}
              </div>
              <h1 className="flex flex-wrap items-baseline gap-3">
                <span className="font-mono text-2xl font-semibold text-terminal-accent">{profile.ticker}</span>
                <span className="text-lg text-terminal-text">{profile.name ?? "—"}</span>
              </h1>
              <dl className="flex flex-wrap gap-x-6 gap-y-1 font-mono text-xs text-terminal-muted">
                {exchange ? (
                  <div>
                    <dt className="sr-only">Exchange</dt>
                    <dd>{exchange}</dd>
                  </div>
                ) : null}
                {profile.sector ? (
                  <div>
                    <dt className="sr-only">Sector</dt>
                    <dd>{profile.sector}</dd>
                  </div>
                ) : null}
                {profile.industry ? (
                  <div>
                    <dt className="sr-only">Industry</dt>
                    <dd>{profile.industry}</dd>
                  </div>
                ) : null}
              </dl>
            </div>
            <div className="flex flex-col items-end gap-3">
              <WatchlistAddButton ticker={profile.ticker} token={token} />
              <div className="flex flex-col items-end gap-1 text-xs">
                <Link
                  href={`/terminal/news?ticker=${encodeURIComponent(profile.ticker)}`}
                  className="text-terminal-accent hover:underline"
                >
                  Related news →
                </Link>
                <Link
                  href={`/terminal/filings?ticker=${encodeURIComponent(profile.ticker)}`}
                  className="text-terminal-accent hover:underline"
                >
                  Filings →
                </Link>
              </div>
              {profile.quote?.last_price ? (
                <div className="text-right">
                  <p className="font-mono text-2xl tabular text-terminal-text">{profile.quote.last_price}</p>
                  {change ? (
                    <p
                      className={`font-mono text-sm tabular ${changeUp ? "text-terminal-up" : "text-terminal-down"}`}
                    >
                      {change}
                    </p>
                  ) : null}
                  {profile.quote.as_of ? (
                    <p className="mt-1 font-mono text-[10px] text-terminal-muted">Quote as of {profile.quote.as_of}</p>
                  ) : null}
                </div>
              ) : (
                <p className="text-right text-xs text-terminal-muted">Demo quote not attached for this symbol.</p>
              )}
            </div>
          </div>
        </header>
      ) : null}

      <section aria-labelledby="price-chart-heading" className="border border-terminal-border bg-terminal-panel p-4">
        <div className="mb-3 flex flex-wrap items-center justify-between gap-3">
          <div>
            <h2 id="price-chart-heading" className="text-sm font-semibold tracking-wide">
              Price history
            </h2>
            <p className="mt-0.5 text-xs text-terminal-muted">Demo OHLC — not live market data.</p>
          </div>
          <div
            className="flex flex-wrap gap-1"
            role="group"
            aria-label="Chart time range"
          >
            {RANGES.map((r) => (
              <button
                key={r}
                type="button"
                aria-pressed={range === r}
                onClick={() => setRange(r)}
                className={`border px-2 py-1 font-mono text-xs ${
                  range === r
                    ? "border-terminal-accent bg-terminal-accent/15 text-terminal-text"
                    : "border-terminal-border text-terminal-muted hover:text-terminal-text"
                }`}
              >
                {r}
              </button>
            ))}
          </div>
        </div>
        {loadingHistory ? (
          <p className="text-sm text-terminal-muted" role="status">
            Loading chart…
          </p>
        ) : null}
        {historyError ? (
          <p className="mb-2 text-sm text-terminal-down" role="status">
            {historyError}
          </p>
        ) : null}
        {!loadingHistory ? <PriceChart bars={bars} ariaLabel={chartLabel} /> : null}
      </section>

      <section aria-labelledby="statements-heading" className="border border-terminal-border bg-terminal-panel p-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 id="statements-heading" className="text-sm font-semibold tracking-wide">
            Financial statements
          </h2>
          {token && facts.length > 0 ? (
            <a
              className="text-xs text-terminal-accent hover:underline"
              href={statementsExportUrl(ticker)}
              onClick={(e) => {
                e.preventDefault();
                fetch(statementsExportUrl(ticker), {
                  headers: { Authorization: `Bearer ${token}` },
                })
                  .then(async (res) => {
                    if (!res.ok) throw new Error("export failed");
                    const blob = await res.blob();
                    const url = URL.createObjectURL(blob);
                    const a = document.createElement("a");
                    a.href = url;
                    a.download = `${ticker}-statements.xlsx`;
                    a.click();
                    URL.revokeObjectURL(url);
                  })
                  .catch(() => undefined);
              }}
            >
              Export XLSX
            </a>
          ) : null}
        </div>
        <p className="mt-1 text-xs text-terminal-muted">
          {factsNotice ?? "Normalized statement facts (USD millions)."}
        </p>
        {facts.length > 0 ? (
          <table className="mt-3 w-full text-left text-sm">
            <thead className="font-mono text-[11px] uppercase tracking-wide text-terminal-muted">
              <tr>
                <th className="py-1">Statement</th>
                <th className="py-1">Line</th>
                <th className="py-1 text-right">Value</th>
                <th className="py-1 text-right">Period</th>
              </tr>
            </thead>
            <tbody>
              {facts.map((f) => (
                <tr key={`${f.statement}-${f.line_item}-${f.period_end}`} className="border-t border-terminal-border/60">
                  <td className="py-1.5 font-mono text-xs">{f.statement}</td>
                  <td className="py-1.5">{f.line_item}</td>
                  <td className="tabular py-1.5 text-right font-mono">{f.value}</td>
                  <td className="py-1.5 text-right font-mono text-xs text-terminal-muted">
                    {f.fiscal_period} {f.fiscal_year}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <p className="mt-3 text-sm text-terminal-muted">No statement facts for this issuer on the current plane.</p>
        )}
      </section>

      <section aria-labelledby="business-summary-heading" className="border border-terminal-border bg-terminal-panel p-4">
        <h2 id="business-summary-heading" className="text-sm font-semibold tracking-wide">
          Business summary
        </h2>
        {profile?.summary ? (
          <p className="mt-3 text-sm leading-relaxed text-terminal-text">{profile.summary}</p>
        ) : (
          <p className="mt-3 text-sm text-terminal-muted">No business summary on file for this demo issuer.</p>
        )}
      </section>
    </div>
  );
}
