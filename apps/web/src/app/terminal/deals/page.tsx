"use client";

import { useEffect, useState } from "react";
import { fetchDeals, type Deal } from "@/lib/api";
import { useSession } from "@/lib/session";

export default function DealsPage() {
  const token = useSession((s) => s.token);
  const [deals, setDeals] = useState<Deal[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [plane, setPlane] = useState("—");
  const [status, setStatus] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [selected, setSelected] = useState<Deal | null>(null);

  useEffect(() => {
    if (!token) return;
    fetchDeals(token, { status: status || undefined })
      .then((res) => {
        setDeals(res.deals);
        setNotice(res.notice);
        setPlane(res.data_plane);
        setSelected(res.deals[0] ?? null);
      })
      .catch((err) => setError(err instanceof Error ? err.message : "Failed"));
  }, [token, status]);

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Deals</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {plane}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          {notice ?? "Precedent transactions (demo seed)."}
        </p>
      </header>

      <div className="flex flex-wrap gap-2">
        {["", "announced", "closed", "terminated"].map((s) => (
          <button
            key={s || "all"}
            type="button"
            onClick={() => setStatus(s)}
            className={`border px-3 py-1.5 font-mono text-xs uppercase ${
              status === s
                ? "border-terminal-accent bg-terminal-accent/10 text-terminal-accent"
                : "border-terminal-border bg-terminal-panel text-terminal-muted"
            }`}
          >
            {s || "all"}
          </button>
        ))}
      </div>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      <div className="grid gap-4 lg:grid-cols-[1.2fr_0.8fr]">
        <section className="border border-terminal-border bg-terminal-panel overflow-x-auto">
          <table className="w-full text-left text-sm">
            <thead className="font-mono text-[11px] uppercase tracking-wide text-terminal-muted">
              <tr>
                <th className="px-3 py-2">Announced</th>
                <th className="px-3 py-2">Acquirer</th>
                <th className="px-3 py-2">Target</th>
                <th className="px-3 py-2">Status</th>
                <th className="px-3 py-2 text-right">Value</th>
                <th className="px-3 py-2 text-right">EV/EBITDA</th>
              </tr>
            </thead>
            <tbody>
              {deals.map((d) => (
                <tr
                  key={d.id}
                  className={`cursor-pointer border-t border-terminal-border/70 ${
                    selected?.id === d.id ? "bg-terminal-bg" : "hover:bg-terminal-bg/60"
                  }`}
                  onClick={() => setSelected(d)}
                >
                  <td className="px-3 py-2 font-mono text-xs">{d.announced_date}</td>
                  <td className="px-3 py-2">
                    <span className="font-mono text-terminal-accent">{d.acquirer_ticker ?? "—"}</span>
                    <div className="text-xs text-terminal-muted">{d.acquirer_name}</div>
                  </td>
                  <td className="px-3 py-2">
                    <span className="font-mono text-terminal-accent">{d.target_ticker ?? "—"}</span>
                    <div className="text-xs text-terminal-muted">{d.target_name}</div>
                  </td>
                  <td className="px-3 py-2 font-mono text-xs uppercase">{d.status}</td>
                  <td className="tabular px-3 py-2 text-right font-mono text-xs">
                    {Number(d.deal_value).toLocaleString()} {d.currency}
                  </td>
                  <td className="tabular px-3 py-2 text-right font-mono">{d.ev_ebitda ?? "—"}</td>
                </tr>
              ))}
            </tbody>
          </table>
          {deals.length === 0 ? (
            <p className="px-3 py-6 text-sm text-terminal-muted">No deals for this filter.</p>
          ) : null}
        </section>

        <aside className="border border-terminal-border bg-terminal-panel px-4 py-3 text-sm">
          {selected ? (
            <>
              <h2 className="font-semibold">
                {selected.acquirer_ticker ?? selected.acquirer_name} →{" "}
                {selected.target_ticker ?? selected.target_name}
              </h2>
              <dl className="mt-3 space-y-2 font-mono text-xs">
                <div className="flex justify-between gap-4">
                  <dt className="text-terminal-muted">Consideration</dt>
                  <dd>{selected.consideration}</dd>
                </div>
                <div className="flex justify-between gap-4">
                  <dt className="text-terminal-muted">Sector</dt>
                  <dd>{selected.sector ?? "—"}</dd>
                </div>
                <div className="flex justify-between gap-4">
                  <dt className="text-terminal-muted">EV / Rev</dt>
                  <dd>{selected.ev_revenue ?? "—"}</dd>
                </div>
                <div className="flex justify-between gap-4">
                  <dt className="text-terminal-muted">Closed</dt>
                  <dd>{selected.closed_date ?? "—"}</dd>
                </div>
              </dl>
              <p className="mt-4 text-terminal-muted">{selected.synopsis}</p>
            </>
          ) : (
            <p className="text-terminal-muted">Select a deal.</p>
          )}
        </aside>
      </div>
    </div>
  );
}
