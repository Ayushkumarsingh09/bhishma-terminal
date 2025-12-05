"use client";

import { FormEvent, useState } from "react";
import { searchCompanies, type SearchHit } from "@/lib/api";
import { useSession } from "@/lib/session";

export default function SearchPage() {
  const token = useSession((s) => s.token);
  const [q, setQ] = useState("AAPL");
  const [hits, setHits] = useState<SearchHit[]>([]);
  const [error, setError] = useState<string | null>(null);

  async function onSubmit(e: FormEvent) {
    e.preventDefault();
    if (!token) return;
    setError(null);
    try {
      setHits(await searchCompanies(token, q));
    } catch (err) {
      setError(err instanceof Error ? err.message : "Search failed");
    }
  }

  return (
    <section className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <h1 className="text-xl font-semibold">Global Search</h1>
        <p className="mt-1 text-sm text-terminal-muted">PostgreSQL-backed MVP (Elasticsearch deferred).</p>
      </header>
      <form onSubmit={onSubmit} className="flex gap-2">
        <input
          value={q}
          onChange={(e) => setQ(e.target.value)}
          className="flex-1 border border-terminal-border bg-terminal-panel px-3 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
        />
        <button type="submit" className="bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg">
          Search
        </button>
      </form>
      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}
      <ul className="divide-y divide-terminal-border border border-terminal-border bg-terminal-panel">
        {hits.map((hit) => (
          <li key={hit.id} className="flex items-center justify-between px-4 py-3 text-sm">
            <span className="font-mono text-terminal-accent">
              {hit.ticker}
              <span className="text-terminal-muted">:{hit.exchange_mic}</span>
            </span>
            <span>{hit.name}</span>
            <span className="text-terminal-muted">{hit.sector}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
