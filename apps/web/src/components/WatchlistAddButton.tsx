"use client";

import { useState } from "react";
import { addTickerToDefaultWatchlist } from "@/lib/api";

type WatchlistAddButtonProps = {
  ticker: string;
  token: string | null;
};

export function WatchlistAddButton({ ticker, token }: WatchlistAddButtonProps) {
  const [message, setMessage] = useState<string | null>(null);
  const [pending, setPending] = useState(false);

  async function onAdd() {
    if (!token) {
      setMessage("Sign in to manage watchlists.");
      return;
    }
    setPending(true);
    setMessage(null);
    try {
      const listName = await addTickerToDefaultWatchlist(token, ticker);
      setMessage(`${ticker} added to “${listName}”.`);
    } catch (err) {
      setMessage(err instanceof Error ? err.message : "Could not update watchlist");
    } finally {
      setPending(false);
    }
  }

  return (
    <div className="flex flex-col items-end gap-1">
      <button
        type="button"
        onClick={onAdd}
        disabled={pending || !token}
        aria-describedby={message ? "watchlist-status" : undefined}
        className="border border-terminal-border bg-terminal-bg px-3 py-1.5 text-sm text-terminal-text transition hover:border-terminal-accent disabled:cursor-not-allowed disabled:opacity-50"
      >
        {pending ? "Adding…" : "Add to watchlist"}
      </button>
      {message ? (
        <p id="watchlist-status" className="max-w-xs text-right text-xs text-terminal-muted" role="status">
          {message}
        </p>
      ) : null}
    </div>
  );
}
