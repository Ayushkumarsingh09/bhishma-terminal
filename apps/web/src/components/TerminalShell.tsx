"use client";



import Link from "next/link";

import { usePathname, useRouter } from "next/navigation";

import { FormEvent, useCallback, useMemo, useState } from "react";

import {

  CommandPalette,

  useCommandPaletteShortcut,

  type CommandItem,

} from "@/components/CommandPalette";

import { searchCompanies, type SearchHit } from "@/lib/api";

import { dataPlaneBadgeLabel } from "@/lib/dataPlaneLabel";

import { useSession } from "@/lib/session";



const NAV = [
  { href: "/terminal", label: "Dashboard" },
  { href: "/terminal/search", label: "Search" },
  { href: "/terminal/companies", label: "Companies" },
  { href: "/terminal/watchlists", label: "Watchlists" },
  { href: "/terminal/markets", label: "Markets" },
  { href: "/terminal/news", label: "News" },
  { href: "/terminal/filings", label: "Filings" },
  { href: "/terminal/screen", label: "Screener" },
  { href: "/terminal/valuation", label: "Valuation" },
  { href: "/terminal/portfolios", label: "Portfolios" },
  { href: "/terminal/research", label: "Research" },
  { href: "/terminal/deals", label: "Deals" },
  { href: "/terminal/ipo", label: "IPO" },
  { href: "/terminal/corpfin", label: "Corp Fin" },
  { href: "/terminal/reports", label: "Reports" },
  { href: "/terminal/admin", label: "Admin" },
  { href: "/terminal/options", label: "Options" },
  { href: "/terminal/fixed-income", label: "Fixed Income" },
  { href: "/terminal/private-markets", label: "Private" },
  { href: "/terminal/macro", label: "Macro" },
];



function isMacPlatform(): boolean {

  if (typeof navigator === "undefined") return false;

  return /Mac|iPhone|iPad/i.test(navigator.platform ?? navigator.userAgent);

}



export function TerminalShell({ children }: { children: React.ReactNode }) {

  const router = useRouter();

  const pathname = usePathname();

  const { token, user, clear } = useSession();

  const [q, setQ] = useState("");

  const [hits, setHits] = useState<SearchHit[]>([]);

  const [searchError, setSearchError] = useState<string | null>(null);

  const [paletteOpen, setPaletteOpen] = useState(false);



  const togglePalette = useCallback(() => setPaletteOpen((o) => !o), []);

  useCommandPaletteShortcut(togglePalette);



  const planeLabel = dataPlaneBadgeLabel(user?.data_plane);

  const modKey = isMacPlatform() ? "⌘" : "Ctrl";



  const commandItems: CommandItem[] = useMemo(

    () => [

      ...NAV.map((item) => ({

        id: item.href,

        label: item.label,

        href: item.href,

        kind: "nav" as const,

      })),

      {

        id: "logout",

        label: "Logout",

        kind: "action" as const,

        onSelect: () => {

          clear();

          router.replace("/login");

        },

      },

    ],

    [clear, router],

  );



  async function onSearch(e: FormEvent) {

    e.preventDefault();

    if (!token || !q.trim()) return;

    setSearchError(null);

    try {

      const results = await searchCompanies(token, q.trim());

      setHits(results);

    } catch (err) {

      setSearchError(err instanceof Error ? err.message : "Search failed");

    }

  }



  function logout() {

    clear();

    router.replace("/login");

  }



  return (

    <div className="flex min-h-screen flex-col">

      <a href="#main-content" className="skip-link">

        Skip to main content

      </a>



      <CommandPalette open={paletteOpen} onOpenChange={setPaletteOpen} items={commandItems} />



      <header className="sticky top-0 z-20 border-b border-terminal-border bg-terminal-bg/90 backdrop-blur">

        <div className="mx-auto flex max-w-[1400px] items-center gap-6 px-4 py-3">

          <Link

            href="/terminal"

            className="font-display text-lg font-semibold tracking-tight focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-terminal-accent focus-visible:ring-offset-2 focus-visible:ring-offset-terminal-bg"

          >

            BHISHMA

          </Link>

          <nav className="hidden items-center gap-4 md:flex" aria-label="Primary navigation">

            {NAV.map((item) => {

              const active =

                pathname === item.href ||

                (item.href !== "/terminal" && pathname.startsWith(item.href));

              return (

                <Link

                  key={item.href}

                  href={item.href}

                  aria-current={active ? "page" : undefined}

                  className="text-sm text-terminal-muted transition hover:text-terminal-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-terminal-accent focus-visible:ring-offset-2 focus-visible:ring-offset-terminal-bg"

                >

                  {item.label}

                </Link>

              );

            })}

          </nav>

          <form

            role="search"

            aria-label="Global company and ticker search"

            onSubmit={onSearch}

            className="relative ml-auto flex min-w-0 max-w-md flex-1"

          >

            <label className="sr-only" htmlFor="global-search">

              Search ticker or company name

            </label>

            <input

              id="global-search"

              name="q"

              type="search"

              value={q}

              onChange={(e) => setQ(e.target.value)}

              placeholder="Search ticker or company"

              autoComplete="off"

              className="w-full border border-terminal-border bg-terminal-panel px-3 py-1.5 font-mono text-sm outline-none focus-visible:ring-2 focus-visible:ring-terminal-accent"

            />

          </form>

          <button

            type="button"

            onClick={() => setPaletteOpen(true)}

            className="hidden items-center gap-2 border border-terminal-border bg-terminal-panel px-2 py-1 font-mono text-[10px] text-terminal-muted transition hover:text-terminal-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-terminal-accent sm:flex"

            aria-label="Open command palette"

            aria-keyshortcuts="Control+K Meta+K"

          >

            <span>Commands</span>

            <kbd className="rounded border border-terminal-border/80 px-1 py-0.5 text-[9px]">

              {modKey}+K

            </kbd>

          </button>

          <div className="flex items-center gap-3 text-xs">

            <span

              className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-1 font-mono uppercase tracking-wide text-terminal-warn"

              title="All figures on this plane are curated demo corpus — not live market data"

            >

              {planeLabel}

            </span>

            <span className="hidden text-terminal-muted sm:inline">{user?.display_name}</span>

            <button

              type="button"

              onClick={logout}

              aria-label="Sign out of Bhishma Terminal"

              className="border border-terminal-border px-2 py-1 text-terminal-muted hover:text-terminal-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-terminal-accent"

            >

              Logout

            </button>

          </div>

        </div>

        {(hits.length > 0 || searchError) && (

          <div

            className="border-t border-terminal-border bg-terminal-panel"

            role="region"

            aria-live="polite"

            aria-label="Search results"

          >

            <div className="mx-auto max-w-[1400px] px-4 py-2">

              {searchError ? (

                <p className="text-sm text-terminal-down">{searchError}</p>

              ) : (

                <ul className="grid gap-1 md:grid-cols-2">

                  {hits.map((hit) => (

                    <li key={hit.id}>

                      <Link

                        href={`/terminal/companies/${encodeURIComponent(hit.ticker)}`}

                        className="flex items-center justify-between border border-terminal-border/70 px-3 py-2 font-mono text-sm transition hover:border-terminal-accent/60 hover:bg-terminal-bg focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-terminal-accent"

                        onClick={() => setHits([])}

                      >

                        <span>

                          <span className="text-terminal-accent">{hit.ticker}</span>{" "}

                          <span className="text-terminal-muted">{hit.exchange_mic}</span>

                        </span>

                        <span className="truncate pl-4 text-terminal-text">{hit.name}</span>

                      </Link>

                    </li>

                  ))}

                </ul>

              )}

            </div>

          </div>

        )}

      </header>



      <div className="mx-auto grid w-full max-w-[1400px] flex-1 gap-4 px-4 py-4 md:grid-cols-[220px_1fr]">

        <aside className="border border-terminal-border bg-terminal-panel p-3" aria-label="Module navigation">

          <p className="font-mono text-[10px] uppercase tracking-[0.2em] text-terminal-muted">Modules</p>

          <ul className="mt-3 space-y-1 text-sm">

            {NAV.map((item) => (

              <li key={item.href}>

                <Link

                  className="block px-2 py-1.5 hover:bg-terminal-bg focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-terminal-accent"

                  href={item.href}

                  aria-current={pathname === item.href ? "page" : undefined}

                >

                  {item.label}

                </Link>

              </li>

            ))}

            <li className="px-2 py-1.5 text-terminal-muted/60">Valuation (M3)</li>

            <li className="px-2 py-1.5 text-terminal-muted/60">Portfolio (M4)</li>

            <li className="px-2 py-1.5 text-terminal-muted/60">AI Research (M5)</li>

          </ul>

        </aside>

        <main id="main-content" tabIndex={-1} className="outline-none">

          {children}

        </main>

      </div>



      <footer className="border-t border-terminal-border bg-terminal-panel/80">

        <div className="mx-auto flex max-w-[1400px] flex-wrap items-center justify-between gap-3 px-4 py-2 font-mono text-[10px] text-terminal-muted">

          <div className="flex flex-wrap items-center gap-4">

            <span aria-label="API latency placeholder">Status: — ms</span>

            <span aria-hidden="true">·</span>

            <span>

              Data plane: <span className="text-terminal-warn">{planeLabel}</span>

            </span>

          </div>

          <div className="flex flex-wrap items-center gap-3">

            <span>

              <kbd className="rounded border border-terminal-border px-1 py-0.5">{modKey}+K</kbd> command palette

            </span>

            <span aria-hidden="true">·</span>

            <span>Curated demo quotes — not live exchange feed</span>

          </div>

        </div>

      </footer>

    </div>

  );

}


