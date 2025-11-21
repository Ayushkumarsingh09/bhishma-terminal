"use client";

import Link from "next/link";
import { FormEvent, useState } from "react";
import { searchCompanies, type SearchHit } from "@/lib/api";
import { useSession } from "@/lib/session";

export default function CompaniesPage() {
  const token = useSession((s) => s.token);
  const [q, setQ] = useState("");
  const [hits, setHits] = useState<SearchHit[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [searched, setSearched] = useState(false);

  async function onSubmit(e: FormEvent) {
    e.preventDefault();
    if (!token || !q.trim()) return;
    setError(null);
    setSearched(true);
    try {
      setHits(await searchCompanies(token, q.trim()));
    } catch (err) {
      setHits([]);
      setError(err instanceof Error ? err.message : "Search failed");
    }
  }

  return (
    <section className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <h1 className="text-xl font-semibold">Companies</h1>
        <p className="mt-1 text-sm text-terminal-muted">
          Search the demo corpus and open a company profile. Quotes and charts are curated — not live feeds.
        </p>
      </header>
      <form onSubmit={onSubmit} className="flex gap-2" role="search" aria-label="Company directory search">
        <label className="sr-only" htmlFor="companies-search">
          Search companies
        </label>
        <input
          id="companies-search"
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder="Ticker or name"
          className="flex-1 border border-terminal-border bg-terminal-panel px-3 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
        />
        <button type="submit" className="bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg">
          Search
        </button>
      </form>
      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}
      {searched && hits.length === 0 && !error ? (
        <p className="text-sm text-terminal-muted">No matches in the demo directory.</p>
      ) : null}
      <ul className="divide-y divide-terminal-border border border-terminal-border bg-terminal-panel">
        {hits.map((hit) => (
          <li key={hit.id}>
            <Link
              href={`/terminal/companies/${encodeURIComponent(hit.ticker)}`}
              className="flex flex-wrap items-center justify-between gap-2 px-4 py-3 text-sm transition hover:bg-terminal-bg focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-terminal-accent"
            >
              <span className="font-mono text-terminal-accent">
                {hit.ticker}
                <span className="text-terminal-muted">:{hit.exchange_mic}</span>
              </span>
              <span className="min-w-0 flex-1 truncate text-terminal-text">{hit.name}</span>
              <span className="text-terminal-muted">{hit.sector}</span>
            </Link>
          </li>
        ))}
      </ul>
    </section>
  );
}
