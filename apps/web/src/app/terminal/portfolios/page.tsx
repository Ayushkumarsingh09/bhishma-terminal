"use client";

import Link from "next/link";
import { FormEvent, useEffect, useState } from "react";
import {
  createPortfolio,
  fetchPortfolio,
  listPortfolios,
  runPortfolioRebalance,
  runPortfolioStress,
  runPortfolioVar,
  upsertPortfolioHolding,
  type PortfolioDetail,
  type PortfolioSummary,
  type StressRow,
  type VarResult,
} from "@/lib/api";
import { useSession } from "@/lib/session";

export default function PortfoliosPage() {
  const token = useSession((s) => s.token);
  const [lists, setLists] = useState<PortfolioSummary[]>([]);
  const [activeId, setActiveId] = useState<string | null>(null);
  const [detail, setDetail] = useState<PortfolioDetail | null>(null);
  const [name, setName] = useState("Satellite");
  const [ticker, setTicker] = useState("MSFT");
  const [quantity, setQuantity] = useState("25");
  const [cost, setCost] = useState("400");
  const [error, setError] = useState<string | null>(null);
  const [varResult, setVarResult] = useState<{ notice: string; result: VarResult } | null>(null);
  const [stress, setStress] = useState<{ notice: string; rows: StressRow[] } | null>(null);
  const [rebalance, setRebalance] = useState<{
    notice: string;
    trades: { ticker: string; side: string; trade_value: string }[];
  } | null>(null);

  async function refresh(selectId?: string) {
    if (!token) return;
    const data = await listPortfolios(token);
    setLists(data);
    const next = selectId ?? activeId ?? data[0]?.id ?? null;
    setActiveId(next);
    if (next) {
      const d = await fetchPortfolio(token, next);
      setDetail(d);
    } else {
      setDetail(null);
    }
  }

  useEffect(() => {
    if (!token) return;
    refresh().catch((err) => setError(err instanceof Error ? err.message : "Failed to load"));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [token]);

  async function onCreate(e: FormEvent) {
    e.preventDefault();
    if (!token) return;
    setError(null);
    try {
      const created = await createPortfolio(token, name.trim() || "Portfolio");
      await refresh(created.id);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Create failed");
    }
  }

  async function onSelect(id: string) {
    if (!token) return;
    setActiveId(id);
    setError(null);
    setVarResult(null);
    setStress(null);
    try {
      setDetail(await fetchPortfolio(token, id));
    } catch (err) {
      setError(err instanceof Error ? err.message : "Load failed");
    }
  }

  async function onAddHolding(e: FormEvent) {
    e.preventDefault();
    if (!token || !activeId) return;
    setError(null);
    try {
      await upsertPortfolioHolding(token, activeId, {
        ticker: ticker.trim(),
        quantity: quantity.trim(),
        cost_basis: cost.trim(),
      });
      setDetail(await fetchPortfolio(token, activeId));
      const data = await listPortfolios(token);
      setLists(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Upsert failed");
    }
  }

  async function onVar() {
    if (!token || !activeId) return;
    setError(null);
    try {
      const out = await runPortfolioVar(token, activeId);
      setVarResult({ notice: out.notice, result: out.result });
    } catch (err) {
      setError(err instanceof Error ? err.message : "VaR failed");
    }
  }

  async function onStress() {
    if (!token || !activeId) return;
    setError(null);
    try {
      const out = await runPortfolioStress(token, activeId);
      setStress({ notice: out.notice, rows: out.result.rows });
    } catch (err) {
      setError(err instanceof Error ? err.message : "Stress failed");
    }
  }

  async function onRebalance() {
    if (!token || !activeId) return;
    setError(null);
    try {
      const out = await runPortfolioRebalance(token, activeId);
      setRebalance({ notice: out.notice, trades: out.result.trades });
    } catch (err) {
      setError(err instanceof Error ? err.message : "Rebalance failed");
    }
  }

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Portfolios</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {detail?.data_plane ?? "—"}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          {detail?.notice ?? "Holdings, marked P&L, historical VaR and parallel stress (demo/sandbox)."}
        </p>
      </header>

      <form onSubmit={onCreate} className="flex flex-wrap gap-2">
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          aria-label="New portfolio name"
          className="border border-terminal-border bg-terminal-panel px-3 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
        />
        <button type="submit" className="bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg">
          Create
        </button>
      </form>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      <div className="grid gap-4 md:grid-cols-[220px_1fr]">
        <ul className="border border-terminal-border bg-terminal-panel">
          {lists.map((p) => (
            <li key={p.id}>
              <button
                type="button"
                onClick={() => onSelect(p.id)}
                className={`flex w-full items-center justify-between px-3 py-2 text-left text-sm ${
                  activeId === p.id ? "bg-terminal-bg text-terminal-accent" : "hover:bg-terminal-bg"
                }`}
              >
                <span>{p.name}</span>
                <span className="font-mono text-xs text-terminal-muted">{p.holding_count}</span>
              </button>
            </li>
          ))}
          {lists.length === 0 ? (
            <li className="px-3 py-4 text-sm text-terminal-muted">No portfolios yet.</li>
          ) : null}
        </ul>

        <div className="space-y-4">
          {detail ? (
            <>
              <section className="grid gap-3 sm:grid-cols-3">
                <Stat label="Market value" value={detail.total_market_value} />
                <Stat label="Cost" value={detail.total_cost} />
                <Stat label="Unrealized P&L" value={detail.total_unrealized_pnl} />
              </section>

              <section className="border border-terminal-border bg-terminal-panel">
                <table className="w-full text-left text-sm">
                  <thead className="font-mono text-[11px] uppercase tracking-wide text-terminal-muted">
                    <tr>
                      <th className="px-3 py-2">Ticker</th>
                      <th className="px-3 py-2 text-right">Qty</th>
                      <th className="px-3 py-2 text-right">Last</th>
                      <th className="px-3 py-2 text-right">MV</th>
                      <th className="px-3 py-2 text-right">U. P&L</th>
                      <th className="px-3 py-2 text-right">Wt</th>
                    </tr>
                  </thead>
                  <tbody>
                    {detail.holdings.map((h) => (
                      <tr key={h.instrument_id} className="border-t border-terminal-border/70">
                        <td className="px-3 py-2 font-mono text-terminal-accent">
                          <Link href={`/terminal/companies/${h.ticker}`}>{h.ticker}</Link>
                        </td>
                        <td className="tabular px-3 py-2 text-right font-mono">{h.quantity}</td>
                        <td className="tabular px-3 py-2 text-right font-mono">{h.last_price ?? "—"}</td>
                        <td className="tabular px-3 py-2 text-right font-mono">{h.market_value ?? "—"}</td>
                        <td className="tabular px-3 py-2 text-right font-mono">{h.unrealized_pnl ?? "—"}</td>
                        <td className="tabular px-3 py-2 text-right font-mono">
                          {h.weight ? `${(Number(h.weight) * 100).toFixed(1)}%` : "—"}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
                {detail.holdings.length === 0 ? (
                  <p className="px-3 py-6 text-sm text-terminal-muted">Empty book — add a holding below.</p>
                ) : null}
              </section>

              <form onSubmit={onAddHolding} className="flex flex-wrap items-end gap-2">
                <Field label="Ticker" value={ticker} onChange={setTicker} />
                <Field label="Qty" value={quantity} onChange={setQuantity} />
                <Field label="Cost" value={cost} onChange={setCost} />
                <button
                  type="submit"
                  className="border border-terminal-border bg-terminal-panel px-4 py-2 text-sm hover:border-terminal-accent"
                >
                  Upsert holding
                </button>
              </form>

              <div className="flex flex-wrap gap-2">
                <button
                  type="button"
                  onClick={onVar}
                  className="bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg"
                >
                  Run VaR (95%)
                </button>
                <button
                  type="button"
                  onClick={onStress}
                  className="border border-terminal-border bg-terminal-panel px-4 py-2 text-sm hover:border-terminal-accent"
                >
                  Stress shocks
                </button>
                <button
                  type="button"
                  onClick={onRebalance}
                  className="border border-terminal-border bg-terminal-panel px-4 py-2 text-sm hover:border-terminal-accent"
                >
                  Equal-weight rebalance
                </button>
              </div>

              {rebalance ? (
                <section className="border border-terminal-border bg-terminal-panel px-4 py-3 text-sm">
                  <p className="text-terminal-muted">{rebalance.notice}</p>
                  <ul className="mt-2 space-y-1 font-mono text-xs">
                    {rebalance.trades.map((t) => (
                      <li key={t.ticker}>
                        {t.ticker}: {t.side} {t.trade_value}
                      </li>
                    ))}
                  </ul>
                </section>
              ) : null}

              {varResult ? (
                <section className="border border-terminal-border bg-terminal-panel px-4 py-3 text-sm">
                  <p className="text-terminal-muted">{varResult.notice}</p>
                  <dl className="mt-2 grid gap-2 sm:grid-cols-4 font-mono text-xs">
                    <div>
                      <dt className="text-terminal-muted">VaR abs</dt>
                      <dd>{varResult.result.var_abs}</dd>
                    </div>
                    <div>
                      <dt className="text-terminal-muted">VaR %</dt>
                      <dd>{(Number(varResult.result.var_pct) * 100).toFixed(2)}%</dd>
                    </div>
                    <div>
                      <dt className="text-terminal-muted">Book</dt>
                      <dd>{varResult.result.portfolio_value}</dd>
                    </div>
                    <div>
                      <dt className="text-terminal-muted">Obs</dt>
                      <dd>{varResult.result.observations}</dd>
                    </div>
                  </dl>
                </section>
              ) : null}

              {stress ? (
                <section className="border border-terminal-border bg-terminal-panel px-4 py-3 text-sm">
                  <p className="text-terminal-muted">{stress.notice}</p>
                  <table className="mt-2 w-full text-left text-sm">
                    <thead className="font-mono text-[11px] uppercase text-terminal-muted">
                      <tr>
                        <th className="py-1">Scenario</th>
                        <th className="py-1 text-right">P&L</th>
                        <th className="py-1 text-right">After</th>
                      </tr>
                    </thead>
                    <tbody>
                      {stress.rows.map((r) => (
                        <tr key={r.scenario} className="border-t border-terminal-border/50 font-mono text-xs">
                          <td className="py-1.5">{r.scenario}</td>
                          <td className="tabular py-1.5 text-right">{r.pnl}</td>
                          <td className="tabular py-1.5 text-right">{r.portfolio_value_after}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </section>
              ) : null}
            </>
          ) : (
            <p className="text-sm text-terminal-muted">Select or create a portfolio.</p>
          )}
        </div>
      </div>
    </div>
  );
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="border border-terminal-border bg-terminal-panel px-3 py-2">
      <div className="font-mono text-[10px] uppercase tracking-wide text-terminal-muted">{label}</div>
      <div className="tabular mt-1 font-mono text-lg">{value}</div>
    </div>
  );
}

function Field({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string;
  onChange: (v: string) => void;
}) {
  return (
    <label className="block text-xs text-terminal-muted">
      {label}
      <input
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className="mt-1 block w-28 border border-terminal-border bg-terminal-panel px-2 py-2 font-mono text-sm text-terminal-fg outline-none ring-terminal-accent focus:ring-1"
      />
    </label>
  );
}
