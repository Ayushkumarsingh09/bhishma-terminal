"use client";

import { useEffect, useState } from "react";
import {
  fetchPrivateCompanies,
  fetchPrivateDeals,
  type PrivateCompany,
  type PrivateDeal,
} from "@/lib/api";
import { useSession } from "@/lib/session";

export default function PrivateMarketsPage() {
  const token = useSession((s) => s.token);
  const [companies, setCompanies] = useState<PrivateCompany[]>([]);
  const [deals, setDeals] = useState<PrivateDeal[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [plane, setPlane] = useState("—");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!token) return;
    Promise.all([fetchPrivateCompanies(token), fetchPrivateDeals(token)])
      .then(([c, d]) => {
        setCompanies(c.companies);
        setDeals(d.deals);
        setNotice(c.notice);
        setPlane(c.data_plane);
      })
      .catch((err) => setError(err instanceof Error ? err.message : "Failed"));
  }, [token]);

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Private Markets</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {plane}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          {notice ?? "Demo private company / deal stubs. Licensing required for production."}
        </p>
      </header>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      <section className="border border-terminal-border bg-terminal-panel overflow-x-auto">
        <h2 className="border-b border-terminal-border px-3 py-2 text-sm font-semibold">Companies</h2>
        <table className="w-full text-left text-sm">
          <thead className="font-mono text-[11px] uppercase text-terminal-muted">
            <tr>
              <th className="px-3 py-2">Name</th>
              <th className="px-3 py-2">Stage</th>
              <th className="px-3 py-2">Sector</th>
              <th className="px-3 py-2">Country</th>
              <th className="px-3 py-2 text-right">Last val</th>
            </tr>
          </thead>
          <tbody>
            {companies.map((c) => (
              <tr key={c.id} className="border-t border-terminal-border/70">
                <td className="px-3 py-2">
                  <div>{c.name}</div>
                  <div className="text-xs text-terminal-muted">{c.description}</div>
                </td>
                <td className="px-3 py-2 font-mono text-xs">{c.stage ?? "—"}</td>
                <td className="px-3 py-2 text-xs">{c.sector ?? "—"}</td>
                <td className="px-3 py-2 font-mono text-xs">{c.country}</td>
                <td className="tabular px-3 py-2 text-right font-mono text-xs">
                  {c.last_valuation
                    ? `${Number(c.last_valuation).toLocaleString()} ${c.currency}`
                    : "—"}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>

      <section className="border border-terminal-border bg-terminal-panel overflow-x-auto">
        <h2 className="border-b border-terminal-border px-3 py-2 text-sm font-semibold">Deals</h2>
        <table className="w-full text-left text-sm">
          <thead className="font-mono text-[11px] uppercase text-terminal-muted">
            <tr>
              <th className="px-3 py-2">Date</th>
              <th className="px-3 py-2">Company</th>
              <th className="px-3 py-2">Type</th>
              <th className="px-3 py-2 text-right">Amount</th>
              <th className="px-3 py-2">Investors</th>
            </tr>
          </thead>
          <tbody>
            {deals.map((d) => (
              <tr key={d.id} className="border-t border-terminal-border/70">
                <td className="px-3 py-2 font-mono text-xs">{d.announced_date ?? "—"}</td>
                <td className="px-3 py-2">
                  <div>{d.company_name}</div>
                  <div className="text-xs text-terminal-muted">{d.synopsis}</div>
                </td>
                <td className="px-3 py-2 font-mono text-xs uppercase">{d.deal_type}</td>
                <td className="tabular px-3 py-2 text-right font-mono text-xs">
                  {d.amount ? `${Number(d.amount).toLocaleString()} ${d.currency}` : "—"}
                </td>
                <td className="px-3 py-2 text-xs text-terminal-muted">
                  {d.investors.join(", ") || "—"}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </div>
  );
}
