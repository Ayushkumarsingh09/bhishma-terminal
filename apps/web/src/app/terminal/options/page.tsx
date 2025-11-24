"use client";

import { FormEvent, useEffect, useState } from "react";
import {
  fetchOptionsChain,
  runBlackScholes,
  type BlackScholesResult,
  type OptionContract,
} from "@/lib/api";
import { useSession } from "@/lib/session";

export default function OptionsPage() {
  const token = useSession((s) => s.token);
  const [ticker, setTicker] = useState("AAPL");
  const [options, setOptions] = useState<OptionContract[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [plane, setPlane] = useState("—");
  const [error, setError] = useState<string | null>(null);
  const [bs, setBs] = useState<BlackScholesResult | null>(null);
  const [form, setForm] = useState({
    spot: "198.45",
    strike: "200",
    time_years: "0.15",
    rate: "0.045",
    dividend_yield: "0.005",
    volatility: "0.21",
    option_type: "call",
  });

  useEffect(() => {
    if (!token) return;
    fetchOptionsChain(token, { ticker })
      .then((res) => {
        setOptions(res.options);
        setNotice(res.notice);
        setPlane(res.data_plane);
      })
      .catch((err) => setError(err instanceof Error ? err.message : "Failed"));
  }, [token, ticker]);

  async function onBs(e: FormEvent) {
    e.preventDefault();
    if (!token) return;
    setError(null);
    try {
      const res = await runBlackScholes(token, form);
      setBs(res.result);
      setNotice(res.notice);
    } catch (err) {
      setError(err instanceof Error ? err.message : "BS failed");
    }
  }

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Options</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {plane}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          {notice ?? "Demo chain + Black-Scholes pricing."}
        </p>
      </header>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      <div className="flex flex-wrap gap-2">
        {["AAPL", "MSFT", "NVDA"].map((t) => (
          <button
            key={t}
            type="button"
            onClick={() => setTicker(t)}
            className={`border px-3 py-1.5 font-mono text-xs ${
              ticker === t
                ? "border-terminal-accent bg-terminal-accent/10 text-terminal-accent"
                : "border-terminal-border bg-terminal-panel text-terminal-muted"
            }`}
          >
            {t}
          </button>
        ))}
      </div>

      <div className="grid gap-4 lg:grid-cols-[1.2fr_0.8fr]">
        <section className="border border-terminal-border bg-terminal-panel overflow-x-auto">
          <table className="w-full text-left text-sm">
            <thead className="font-mono text-[11px] uppercase text-terminal-muted">
              <tr>
                <th className="px-3 py-2">Expiry</th>
                <th className="px-3 py-2">Type</th>
                <th className="px-3 py-2 text-right">Strike</th>
                <th className="px-3 py-2 text-right">Bid</th>
                <th className="px-3 py-2 text-right">Ask</th>
                <th className="px-3 py-2 text-right">IV</th>
                <th className="px-3 py-2 text-right">OI</th>
              </tr>
            </thead>
            <tbody>
              {options.map((o) => (
                <tr key={o.id} className="border-t border-terminal-border/70">
                  <td className="px-3 py-2 font-mono text-xs">{o.expiry}</td>
                  <td className="px-3 py-2 font-mono text-xs uppercase">{o.option_type}</td>
                  <td className="tabular px-3 py-2 text-right font-mono">{o.strike}</td>
                  <td className="tabular px-3 py-2 text-right font-mono">{o.bid ?? "—"}</td>
                  <td className="tabular px-3 py-2 text-right font-mono">{o.ask ?? "—"}</td>
                  <td className="tabular px-3 py-2 text-right font-mono">
                    {o.iv ? `${(Number(o.iv) * 100).toFixed(1)}%` : "—"}
                  </td>
                  <td className="tabular px-3 py-2 text-right font-mono text-xs">
                    {o.open_interest}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          {options.length === 0 ? (
            <p className="px-3 py-6 text-sm text-terminal-muted">No contracts.</p>
          ) : null}
        </section>

        <section className="border border-terminal-border bg-terminal-panel px-4 py-3">
          <h2 className="font-semibold">Black-Scholes</h2>
          <form onSubmit={onBs} className="mt-3 grid grid-cols-2 gap-2">
            {(Object.keys(form) as (keyof typeof form)[]).map((key) => (
              <label key={key} className="block text-[11px] text-terminal-muted">
                {key}
                <input
                  value={form[key]}
                  onChange={(e) => setForm({ ...form, [key]: e.target.value })}
                  className="mt-1 w-full border border-terminal-border bg-terminal-bg px-2 py-1.5 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
                />
              </label>
            ))}
            <button
              type="submit"
              className="col-span-2 mt-2 bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg"
            >
              Price
            </button>
          </form>
          {bs ? (
            <dl className="mt-4 grid grid-cols-2 gap-2 font-mono text-xs">
              <div>
                <dt className="text-terminal-muted">Price</dt>
                <dd>{bs.price}</dd>
              </div>
              <div>
                <dt className="text-terminal-muted">Delta</dt>
                <dd>{bs.delta}</dd>
              </div>
              <div>
                <dt className="text-terminal-muted">Gamma</dt>
                <dd>{bs.gamma}</dd>
              </div>
              <div>
                <dt className="text-terminal-muted">Vega</dt>
                <dd>{bs.vega}</dd>
              </div>
              <div>
                <dt className="text-terminal-muted">Theta</dt>
                <dd>{bs.theta}</dd>
              </div>
              <div>
                <dt className="text-terminal-muted">Rho</dt>
                <dd>{bs.rho}</dd>
              </div>
            </dl>
          ) : null}
        </section>
      </div>
    </div>
  );
}
