"use client";

import { FormEvent, useState } from "react";
import {
  runAccretion,
  runLbo,
  type AccretionResult,
  type LboResult,
} from "@/lib/api";
import { useSession } from "@/lib/session";

const DEFAULT_ACCRETION = {
  acquirer_net_income: "1000",
  acquirer_shares: "100",
  target_net_income: "200",
  offer_value: "2000",
  stock_pct: "0.40",
  acquirer_share_price: "50",
  synergies: "50",
  tax_rate: "0.25",
  debt_interest_rate: "0.05",
};

const DEFAULT_LBO = {
  entry_ebitda: "100",
  entry_multiple: "10",
  entry_debt: "600",
  hold_years: "5",
  ebitda_growth: "0.05",
  annual_debt_paydown: "40",
  exit_multiple: "10",
};

export default function CorpfinPage() {
  const token = useSession((s) => s.token);
  const [accForm, setAccForm] = useState(DEFAULT_ACCRETION);
  const [lboForm, setLboForm] = useState(DEFAULT_LBO);
  const [acc, setAcc] = useState<AccretionResult | null>(null);
  const [lbo, setLbo] = useState<LboResult | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function onAccretion(e: FormEvent) {
    e.preventDefault();
    if (!token) return;
    setError(null);
    try {
      const res = await runAccretion(token, accForm);
      setAcc(res.result);
      setNotice(res.notice);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Accretion failed");
    }
  }

  async function onLbo(e: FormEvent) {
    e.preventDefault();
    if (!token) return;
    setError(null);
    try {
      const res = await runLbo(token, lboForm);
      setLbo(res.result);
      setNotice(res.notice);
    } catch (err) {
      setError(err instanceof Error ? err.message : "LBO failed");
    }
  }

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <h1 className="text-xl font-semibold">Corp Fin</h1>
        <p className="mt-1 text-sm text-terminal-muted">
          {notice ?? "Accretion/dilution and simplified LBO (decimal-string engines)."}
        </p>
      </header>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      <div className="grid gap-4 lg:grid-cols-2">
        <section className="border border-terminal-border bg-terminal-panel px-4 py-3">
          <h2 className="font-semibold">Accretion / Dilution</h2>
          <form onSubmit={onAccretion} className="mt-3 grid grid-cols-2 gap-2">
            {(Object.keys(accForm) as (keyof typeof accForm)[]).map((key) => (
              <label key={key} className="block text-[11px] text-terminal-muted">
                {key}
                <input
                  value={accForm[key]}
                  onChange={(e) => setAccForm({ ...accForm, [key]: e.target.value })}
                  className="mt-1 w-full border border-terminal-border bg-terminal-bg px-2 py-1.5 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
                />
              </label>
            ))}
            <button
              type="submit"
              className="col-span-2 mt-2 bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg"
            >
              Run
            </button>
          </form>
          {acc ? (
            <dl className="mt-4 grid grid-cols-2 gap-2 font-mono text-xs">
              <Stat label="Acquirer EPS" value={acc.acquirer_eps} />
              <Stat label="PF EPS" value={acc.pro_forma_eps} />
              <Stat
                label="Accretion %"
                value={`${(Number(acc.accretion_pct) * 100).toFixed(2)}%`}
              />
              <Stat label="Accretive?" value={acc.accretive ? "YES" : "NO"} />
              <Stat label="New shares" value={acc.new_shares_issued} />
              <Stat label="Combined NI" value={acc.combined_net_income} />
            </dl>
          ) : null}
        </section>

        <section className="border border-terminal-border bg-terminal-panel px-4 py-3">
          <h2 className="font-semibold">LBO (simplified)</h2>
          <form onSubmit={onLbo} className="mt-3 grid grid-cols-2 gap-2">
            {(Object.keys(lboForm) as (keyof typeof lboForm)[]).map((key) => (
              <label key={key} className="block text-[11px] text-terminal-muted">
                {key}
                <input
                  value={lboForm[key]}
                  onChange={(e) => setLboForm({ ...lboForm, [key]: e.target.value })}
                  className="mt-1 w-full border border-terminal-border bg-terminal-bg px-2 py-1.5 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
                />
              </label>
            ))}
            <button
              type="submit"
              className="col-span-2 mt-2 border border-terminal-border bg-terminal-bg px-4 py-2 text-sm hover:border-terminal-accent"
            >
              Run
            </button>
          </form>
          {lbo ? (
            <dl className="mt-4 grid grid-cols-2 gap-2 font-mono text-xs">
              <Stat label="Entry EV" value={lbo.entry_enterprise_value} />
              <Stat label="Entry equity" value={lbo.entry_equity} />
              <Stat label="Exit EV" value={lbo.exit_enterprise_value} />
              <Stat label="Exit equity" value={lbo.exit_equity} />
              <Stat label="MOIC" value={lbo.moic} />
              <Stat label="IRR" value={`${(Number(lbo.irr) * 100).toFixed(2)}%`} />
            </dl>
          ) : null}
        </section>
      </div>
    </div>
  );
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <dt className="text-terminal-muted">{label}</dt>
      <dd className="tabular text-sm">{value}</dd>
    </div>
  );
}
