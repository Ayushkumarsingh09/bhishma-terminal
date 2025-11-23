"use client";

import { FormEvent, useEffect, useState } from "react";
import { createReport, listReports, reportDownloadUrl, type ReportJob } from "@/lib/api";
import { useSession } from "@/lib/session";

export default function ReportsPage() {
  const token = useSession((s) => s.token);
  const [jobs, setJobs] = useState<ReportJob[]>([]);
  const [ticker, setTicker] = useState("AAPL");
  const [reportType, setReportType] = useState<"company_brief" | "company_brief_pptx">(
    "company_brief",
  );
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function refresh() {
    if (!token) return;
    const res = await listReports(token);
    setJobs(res.jobs);
    setNotice(res.notice);
  }

  useEffect(() => {
    if (!token) return;
    refresh().catch((err) => setError(err instanceof Error ? err.message : "Failed"));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [token]);

  async function onCreate(e: FormEvent) {
    e.preventDefault();
    if (!token) return;
    setBusy(true);
    setError(null);
    try {
      await createReport(token, { ticker: ticker.trim(), report_type: reportType });
      await refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Create failed");
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <h1 className="text-xl font-semibold">Reports</h1>
        <p className="mt-1 text-sm text-terminal-muted">
          {notice ?? "PDF company brief jobs (M7). PPTX deferred."}
        </p>
      </header>

      <form onSubmit={onCreate} className="flex flex-wrap gap-2">
        <input
          value={ticker}
          onChange={(e) => setTicker(e.target.value)}
          aria-label="Ticker"
          className="w-28 border border-terminal-border bg-terminal-panel px-3 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
        />
        <select
          value={reportType}
          onChange={(e) => setReportType(e.target.value as typeof reportType)}
          className="border border-terminal-border bg-terminal-panel px-3 py-2 font-mono text-sm"
        >
          <option value="company_brief">PDF</option>
          <option value="company_brief_pptx">PPTX</option>
        </select>
        <button
          type="submit"
          disabled={busy}
          className="bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg disabled:opacity-50"
        >
          {busy ? "Generating…" : "Generate brief"}
        </button>
      </form>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      <section className="border border-terminal-border bg-terminal-panel overflow-x-auto">
        <table className="w-full text-left text-sm">
          <thead className="font-mono text-[11px] uppercase text-terminal-muted">
            <tr>
              <th className="px-3 py-2">Title</th>
              <th className="px-3 py-2">Status</th>
              <th className="px-3 py-2">Type</th>
              <th className="px-3 py-2 text-right">Size</th>
              <th className="px-3 py-2">Created</th>
              <th className="px-3 py-2" />
            </tr>
          </thead>
          <tbody>
            {jobs.map((j) => (
              <tr key={j.id} className="border-t border-terminal-border/70">
                <td className="px-3 py-2">{j.title}</td>
                <td className="px-3 py-2 font-mono text-xs uppercase">{j.status}</td>
                <td className="px-3 py-2 font-mono text-xs">{j.report_type}</td>
                <td className="tabular px-3 py-2 text-right font-mono text-xs">
                  {j.byte_size ?? "—"}
                </td>
                <td className="px-3 py-2 font-mono text-xs">
                  {new Date(j.created_at).toLocaleString()}
                </td>
                <td className="px-3 py-2 text-right">
                  {j.status === "completed" && token ? (
                    <a
                      href={reportDownloadUrl(j.id)}
                      className="font-mono text-xs text-terminal-accent hover:underline"
                      onClick={async (e) => {
                        e.preventDefault();
                        const res = await fetch(reportDownloadUrl(j.id), {
                          headers: { Authorization: `Bearer ${token}` },
                        });
                        if (!res.ok) {
                          setError("Download failed");
                          return;
                        }
                        const blob = await res.blob();
                        const url = URL.createObjectURL(blob);
                        const a = document.createElement("a");
                        a.href = url;
                        a.download = `${j.title.replace(/\s+/g, "_")}.pdf`;
                        a.click();
                        URL.revokeObjectURL(url);
                      }}
                    >
                      Download
                    </a>
                  ) : null}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        {jobs.length === 0 ? (
          <p className="px-3 py-6 text-sm text-terminal-muted">No report jobs yet.</p>
        ) : null}
      </section>
    </div>
  );
}
