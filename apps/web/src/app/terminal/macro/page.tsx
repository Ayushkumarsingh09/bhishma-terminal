"use client";

import { useEffect, useState } from "react";
import { fetchMacroSeries, fetchMacroDetail, type MacroSeries } from "@/lib/api";
import { useSession } from "@/lib/session";

export default function MacroPage() {
  const token = useSession((s) => s.token);
  const [series, setSeries] = useState<MacroSeries[]>([]);
  const [active, setActive] = useState<string | null>(null);
  const [obs, setObs] = useState<{ date: string; value: string }[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [plane, setPlane] = useState("—");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!token) return;
    fetchMacroSeries(token)
      .then((res) => {
        setSeries(res.series);
        setNotice(res.notice);
        setPlane(res.data_plane);
        const first = res.series[0]?.series_id;
        if (first) setActive(first);
      })
      .catch((err) => setError(err instanceof Error ? err.message : "Failed"));
  }, [token]);

  useEffect(() => {
    if (!token || !active) return;
    fetchMacroDetail(token, active)
      .then((res) => setObs(res.observations))
      .catch((err) => setError(err instanceof Error ? err.message : "Detail failed"));
  }, [token, active]);

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Macro</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {plane}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          {notice ?? "Demo macro series (FRED-like stubs)."}
        </p>
      </header>
      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}
      <div className="grid gap-4 md:grid-cols-[240px_1fr]">
        <ul className="border border-terminal-border bg-terminal-panel">
          {series.map((s) => (
            <li key={s.series_id}>
              <button
                type="button"
                onClick={() => setActive(s.series_id)}
                className={`w-full px-3 py-2 text-left text-sm ${
                  active === s.series_id ? "bg-terminal-bg text-terminal-accent" : "hover:bg-terminal-bg"
                }`}
              >
                <div className="font-mono text-xs">{s.series_id}</div>
                <div className="text-xs text-terminal-muted">{s.title}</div>
              </button>
            </li>
          ))}
        </ul>
        <section className="border border-terminal-border bg-terminal-panel overflow-x-auto">
          <table className="w-full text-left text-sm">
            <thead className="font-mono text-[11px] uppercase text-terminal-muted">
              <tr>
                <th className="px-3 py-2">Date</th>
                <th className="px-3 py-2 text-right">Value</th>
              </tr>
            </thead>
            <tbody>
              {obs.map((o) => (
                <tr key={o.date} className="border-t border-terminal-border/70">
                  <td className="px-3 py-2 font-mono text-xs">{o.date}</td>
                  <td className="tabular px-3 py-2 text-right font-mono">{o.value}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      </div>
    </div>
  );
}
