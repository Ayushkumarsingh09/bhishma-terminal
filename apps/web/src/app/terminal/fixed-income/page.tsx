"use client";

import { FormEvent, useEffect, useState } from "react";
import {
  fetchBonds,
  runBondDuration,
  type Bond,
  type BondDurationResult,
} from "@/lib/api";
import { useSession } from "@/lib/session";

export default function FixedIncomePage() {
  const token = useSession((s) => s.token);
  const [bonds, setBonds] = useState<Bond[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [plane, setPlane] = useState("—");
  const [error, setError] = useState<string | null>(null);
  const [dur, setDur] = useState<BondDurationResult | null>(null);
  const [form, setForm] = useState({
    face: "100",
    coupon_rate: "0.035",
    yield_rate: "0.038",
    years_to_maturity: "2.5",
    frequency: "2",
  });

  useEffect(() => {
    if (!token) return;
    fetchBonds(token)
      .then((res) => {
        setBonds(res.bonds);
        setNotice(res.notice);
        setPlane(res.data_plane);
      })
      .catch((err) => setError(err instanceof Error ? err.message : "Failed"));
  }, [token]);

  async function onDuration(e: FormEvent) {
    e.preventDefault();
    if (!token) return;
    setError(null);
    try {
      const res = await runBondDuration(token, form);
      setDur(res.result);
      setNotice(res.notice);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Duration failed");
    }
  }

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Fixed Income</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {plane}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          {notice ?? "Demo bonds + duration/convexity."}
        </p>
      </header>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      <div className="grid gap-4 lg:grid-cols-[1.2fr_0.8fr]">
        <section className="border border-terminal-border bg-terminal-panel overflow-x-auto">
          <table className="w-full text-left text-sm">
            <thead className="font-mono text-[11px] uppercase text-terminal-muted">
              <tr>
                <th className="px-3 py-2">Issuer</th>
                <th className="px-3 py-2">ISIN</th>
                <th className="px-3 py-2 text-right">Coupon</th>
                <th className="px-3 py-2">Maturity</th>
                <th className="px-3 py-2 text-right">YTM</th>
                <th className="px-3 py-2 text-right">Price</th>
                <th className="px-3 py-2">Rating</th>
              </tr>
            </thead>
            <tbody>
              {bonds.map((b) => (
                <tr
                  key={b.id}
                  className="cursor-pointer border-t border-terminal-border/70 hover:bg-terminal-bg/60"
                  onClick={() =>
                    setForm({
                      face: "100",
                      coupon_rate: b.coupon_rate,
                      yield_rate: b.yield_rate,
                      years_to_maturity: String(
                        Math.max(
                          0.25,
                          (new Date(b.maturity).getTime() - Date.now()) /
                            (365.25 * 24 * 3600 * 1000),
                        ).toFixed(2),
                      ),
                      frequency: String(b.frequency),
                    })
                  }
                >
                  <td className="px-3 py-2">
                    <div>{b.issuer}</div>
                    <div className="font-mono text-xs text-terminal-accent">{b.ticker ?? "—"}</div>
                  </td>
                  <td className="px-3 py-2 font-mono text-xs">{b.isin}</td>
                  <td className="tabular px-3 py-2 text-right font-mono">
                    {(Number(b.coupon_rate) * 100).toFixed(2)}%
                  </td>
                  <td className="px-3 py-2 font-mono text-xs">{b.maturity}</td>
                  <td className="tabular px-3 py-2 text-right font-mono">
                    {(Number(b.yield_rate) * 100).toFixed(2)}%
                  </td>
                  <td className="tabular px-3 py-2 text-right font-mono">{b.price}</td>
                  <td className="px-3 py-2 font-mono text-xs">{b.rating ?? "—"}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>

        <section className="border border-terminal-border bg-terminal-panel px-4 py-3">
          <h2 className="font-semibold">Duration</h2>
          <p className="mt-1 text-xs text-terminal-muted">Click a bond to load inputs.</p>
          <form onSubmit={onDuration} className="mt-3 grid grid-cols-2 gap-2">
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
              className="col-span-2 mt-2 border border-terminal-border bg-terminal-bg px-4 py-2 text-sm hover:border-terminal-accent"
            >
              Compute
            </button>
          </form>
          {dur ? (
            <dl className="mt-4 grid grid-cols-2 gap-2 font-mono text-xs">
              <div>
                <dt className="text-terminal-muted">Dirty price</dt>
                <dd>{dur.dirty_price}</dd>
              </div>
              <div>
                <dt className="text-terminal-muted">Macaulay</dt>
                <dd>{dur.macaulay_duration}</dd>
              </div>
              <div>
                <dt className="text-terminal-muted">Modified</dt>
                <dd>{dur.modified_duration}</dd>
              </div>
              <div>
                <dt className="text-terminal-muted">Convexity</dt>
                <dd>{dur.convexity}</dd>
              </div>
            </dl>
          ) : null}
        </section>
      </div>
    </div>
  );
}
