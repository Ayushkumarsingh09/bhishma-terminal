"use client";

import { useEffect, useState } from "react";
import { fetchIpos, type Ipo } from "@/lib/api";
import { useSession } from "@/lib/session";

export default function IpoPage() {
  const token = useSession((s) => s.token);
  const [ipos, setIpos] = useState<Ipo[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [plane, setPlane] = useState("—");
  const [status, setStatus] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!token) return;
    fetchIpos(token, { status: status || undefined })
      .then((res) => {
        setIpos(res.ipos);
        setNotice(res.notice);
        setPlane(res.data_plane);
      })
      .catch((err) => setError(err instanceof Error ? err.message : "Failed"));
  }, [token, status]);

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">IPO Pipeline</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {plane}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">{notice ?? "Demo IPO calendar."}</p>
      </header>

      <div className="flex flex-wrap gap-2">
        {["", "filed", "roadshow", "priced", "withdrawn"].map((s) => (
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

      <section className="border border-terminal-border bg-terminal-panel overflow-x-auto">
        <table className="w-full text-left text-sm">
          <thead className="font-mono text-[11px] uppercase tracking-wide text-terminal-muted">
            <tr>
              <th className="px-3 py-2">Company</th>
              <th className="px-3 py-2">Ticker</th>
              <th className="px-3 py-2">Status</th>
              <th className="px-3 py-2">Exchange</th>
              <th className="px-3 py-2">Filed</th>
              <th className="px-3 py-2 text-right">Range</th>
              <th className="px-3 py-2 text-right">Size</th>
              <th className="px-3 py-2">Leads</th>
            </tr>
          </thead>
          <tbody>
            {ipos.map((ipo) => (
              <tr key={ipo.id} className="border-t border-terminal-border/70">
                <td className="px-3 py-2">
                  <div>{ipo.company_name}</div>
                  <div className="text-xs text-terminal-muted">{ipo.synopsis}</div>
                </td>
                <td className="px-3 py-2 font-mono text-terminal-accent">
                  {ipo.expected_ticker ?? "—"}
                </td>
                <td className="px-3 py-2 font-mono text-xs uppercase">{ipo.status}</td>
                <td className="px-3 py-2 font-mono text-xs">{ipo.exchange ?? "—"}</td>
                <td className="px-3 py-2 font-mono text-xs">{ipo.filing_date ?? "—"}</td>
                <td className="tabular px-3 py-2 text-right font-mono text-xs">
                  {ipo.expected_price_low && ipo.expected_price_high
                    ? `${ipo.expected_price_low}–${ipo.expected_price_high}`
                    : "—"}
                </td>
                <td className="tabular px-3 py-2 text-right font-mono text-xs">
                  {ipo.deal_size ? Number(ipo.deal_size).toLocaleString() : "—"}
                </td>
                <td className="px-3 py-2 text-xs text-terminal-muted">
                  {ipo.lead_underwriters.join(", ") || "—"}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        {ipos.length === 0 ? (
          <p className="px-3 py-6 text-sm text-terminal-muted">No IPO names for this filter.</p>
        ) : null}
      </section>
    </div>
  );
}
