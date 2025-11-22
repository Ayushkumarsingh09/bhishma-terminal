"use client";

import { FormEvent, useMemo, useState } from "react";
import {
  runComps,
  runDcf,
  runDcfSensitivity,
  type CompPeerInput,
  type CompsResult,
  type DcfResult,
  type SensitivityCell,
} from "@/lib/api";
import { dataPlaneBadgeLabel } from "@/lib/dataPlaneLabel";
import { useSession } from "@/lib/session";

const DEFAULT_DCF = {
  fcf: "100,110,120",
  wacc: "0.09",
  terminal_growth: "0.02",
  net_debt: "50",
  shares: "10",
};

export default function ValuationPage() {
  const token = useSession((s) => s.token);
  const plane = useSession((s) => s.user?.data_plane ?? "demo");
  const [dcfForm, setDcfForm] = useState(DEFAULT_DCF);
  const [dcf, setDcf] = useState<DcfResult | null>(null);
  const [sens, setSens] = useState<SensitivityCell[]>([]);
  const [comps, setComps] = useState<CompsResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const waccs = useMemo(() => ["0.08", "0.09", "0.10"], []);
  const growths = useMemo(() => ["0.015", "0.02", "0.025"], []);

  async function onDcf(e: FormEvent) {
    e.preventDefault();
    if (!token) return;
    setError(null);
    try {
      const fcf = dcfForm.fcf.split(",").map((s) => s.trim()).filter(Boolean);
      const base = {
        fcf,
        wacc: dcfForm.wacc,
        terminal_growth: dcfForm.terminal_growth,
        net_debt: dcfForm.net_debt,
        shares: dcfForm.shares,
      };
      const res = await runDcf(token, base);
      setDcf(res.result);
      setNotice(res.notice);
      const grid = await runDcfSensitivity(token, { base, waccs, growths });
      setSens(grid.result.cells);
    } catch (err) {
      setError(err instanceof Error ? err.message : "DCF failed");
    }
  }

  async function onComps(e: FormEvent) {
    e.preventDefault();
    if (!token) return;
    setError(null);
    const peers: CompPeerInput[] = [
      {
        ticker: "AAPL",
        enterprise_value: "3500000",
        revenue: "391035",
        ebitda: "130000",
        net_income: "93736",
        equity_value: "3400000",
      },
      {
        ticker: "MSFT",
        enterprise_value: "3200000",
        revenue: "245122",
        ebitda: "120000",
        net_income: "88136",
        equity_value: "3100000",
      },
      {
        ticker: "NVDA",
        enterprise_value: "2800000",
        revenue: "130497",
        ebitda: "90000",
        net_income: "72767",
        equity_value: "2750000",
      },
    ];
    try {
      const res = await runComps(token, peers);
      setComps(res.result);
      setNotice(res.notice);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Comps failed");
    }
  }

  return (
    <div className="space-y-6">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Valuation</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {dataPlaneBadgeLabel(plane)}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          {notice ?? "DCF, sensitivity, and trading comps — model estimates, not advice."}
        </p>
      </header>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      <section className="border border-terminal-border bg-terminal-panel p-4">
        <h2 className="text-sm font-semibold tracking-wide">DCF (Gordon)</h2>
        <form onSubmit={onDcf} className="mt-3 grid gap-2 md:grid-cols-3">
          {(
            [
              ["fcf", "FCF years (comma)"],
              ["wacc", "WACC"],
              ["terminal_growth", "Terminal g"],
              ["net_debt", "Net debt"],
              ["shares", "Shares"],
            ] as const
          ).map(([key, label]) => (
            <label key={key} className="text-xs text-terminal-muted">
              {label}
              <input
                className="mt-1 w-full border border-terminal-border bg-terminal-bg px-2 py-1.5 font-mono text-sm text-terminal-text"
                value={dcfForm[key]}
                onChange={(e) => setDcfForm((f) => ({ ...f, [key]: e.target.value }))}
              />
            </label>
          ))}
          <div className="flex items-end">
            <button type="submit" className="bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg">
              Run DCF + sensitivity
            </button>
          </div>
        </form>
        {dcf ? (
          <dl className="mt-4 grid gap-2 font-mono text-sm md:grid-cols-3">
            <div>
              <dt className="text-terminal-muted">EV</dt>
              <dd>{dcf.enterprise_value}</dd>
            </div>
            <div>
              <dt className="text-terminal-muted">Equity</dt>
              <dd>{dcf.equity_value}</dd>
            </div>
            <div>
              <dt className="text-terminal-muted">$/share</dt>
              <dd className="text-terminal-accent">{dcf.value_per_share}</dd>
            </div>
          </dl>
        ) : null}
      </section>

      {sens.length > 0 ? (
        <section className="border border-terminal-border bg-terminal-panel p-4">
          <h2 className="text-sm font-semibold tracking-wide">Sensitivity ($/share)</h2>
          <table className="mt-3 w-full text-left text-sm">
            <thead className="font-mono text-[11px] uppercase text-terminal-muted">
              <tr>
                <th className="py-1">WACC \\ g</th>
                {growths.map((g) => (
                  <th key={g} className="py-1 text-right">
                    {g}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {waccs.map((w) => (
                <tr key={w} className="border-t border-terminal-border/60">
                  <td className="py-1.5 font-mono">{w}</td>
                  {growths.map((g) => {
                    const cell = sens.find((c) => c.wacc === w && c.terminal_growth === g);
                    return (
                      <td key={g} className="tabular py-1.5 text-right font-mono">
                        {cell?.value_per_share ?? cell?.error ?? "—"}
                      </td>
                    );
                  })}
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      ) : null}

      <section className="border border-terminal-border bg-terminal-panel p-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="text-sm font-semibold tracking-wide">Trading comps (demo peers)</h2>
          <form onSubmit={onComps}>
            <button type="submit" className="border border-terminal-border px-3 py-1.5 text-sm hover:border-terminal-accent">
              Run comps
            </button>
          </form>
        </div>
        {comps ? (
          <>
            <p className="mt-2 font-mono text-xs text-terminal-muted">
              medians EV/Rev={comps.median_ev_revenue ?? "—"} EV/EBITDA={comps.median_ev_ebitda ?? "—"} P/E=
              {comps.median_pe ?? "—"}
            </p>
            <table className="mt-3 w-full text-left text-sm">
              <thead className="font-mono text-[11px] uppercase text-terminal-muted">
                <tr>
                  <th className="py-1">Ticker</th>
                  <th className="py-1 text-right">EV/Rev</th>
                  <th className="py-1 text-right">EV/EBITDA</th>
                  <th className="py-1 text-right">P/E</th>
                </tr>
              </thead>
              <tbody>
                {comps.peers.map((p) => (
                  <tr key={p.ticker} className="border-t border-terminal-border/60">
                    <td className="py-1.5 font-mono text-terminal-accent">{p.ticker}</td>
                    <td className="tabular py-1.5 text-right font-mono">{p.ev_revenue ?? "—"}</td>
                    <td className="tabular py-1.5 text-right font-mono">{p.ev_ebitda ?? "—"}</td>
                    <td className="tabular py-1.5 text-right font-mono">{p.pe ?? "—"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        ) : null}
      </section>
    </div>
  );
}
