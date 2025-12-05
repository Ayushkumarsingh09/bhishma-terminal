"use client";

import { useEffect, useMemo, useState } from "react";
import { wsBase } from "@/lib/wsBase";

export type StreamQuote = {
  instrument_id: string;
  ticker: string;
  name: string;
  exchange_mic: string;
  last_price: string;
  change_pct: string;
  volume: number;
  as_of: string;
};

type QuoteMap = Record<string, StreamQuote>;

/**
 * Subscribe to demo-plane simulated quote ticks via gateway WebSocket.
 */
export function useQuoteStream(
  token: string | null,
  tickers: string[],
): {
  quotes: QuoteMap;
  connected: boolean;
  notice: string | null;
} {
  const [quotes, setQuotes] = useState<QuoteMap>({});
  const [connected, setConnected] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);

  const key = useMemo(
    () =>
      [...new Set(tickers.map((t) => t.trim().toUpperCase()).filter(Boolean))].sort().join(","),
    [tickers],
  );

  useEffect(() => {
    if (!token || !key) {
      setConnected(false);
      return;
    }

    const list = key.split(",");
    let disposed = false;
    let socket: WebSocket | null = null;
    let retryMs = 1000;
    let retryTimer: ReturnType<typeof setTimeout> | undefined;
    let intentionalClose = false;

    function connect() {
      if (disposed) return;
      const url = `${wsBase()}/api/v1/market/stream?access_token=${encodeURIComponent(token!)}`;
      socket = new WebSocket(url);

      socket.onopen = () => {
        if (disposed) return;
        setConnected(true);
        retryMs = 1000;
        socket?.send(JSON.stringify({ op: "subscribe", tickers: list }));
      };

      socket.onmessage = (ev) => {
        try {
          const msg = JSON.parse(String(ev.data)) as {
            type?: string;
            notice?: string;
            quote?: StreamQuote;
          };
          if (msg.notice) setNotice(msg.notice);
          if (msg.type === "quote" && msg.quote?.ticker) {
            const t = msg.quote.ticker.toUpperCase();
            setQuotes((prev) => ({ ...prev, [t]: msg.quote! }));
          }
        } catch {
          /* ignore malformed */
        }
      };

      socket.onclose = () => {
        setConnected(false);
        if (disposed || intentionalClose) return;
        retryTimer = setTimeout(() => {
          retryMs = Math.min(retryMs * 2, 15000);
          connect();
        }, retryMs);
      };

      socket.onerror = () => {
        socket?.close();
      };
    }

    connect();

    return () => {
      disposed = true;
      intentionalClose = true;
      if (retryTimer) clearTimeout(retryTimer);
      socket?.close();
    };
  }, [token, key]);

  return { quotes, connected, notice };
}

export function mergeQuoteCard<
  T extends { ticker: string; last_price: string; change_pct: string; volume?: number },
>(row: T, live: QuoteMap): T {
  const hit = live[row.ticker.toUpperCase()];
  if (!hit) return row;
  return {
    ...row,
    last_price: hit.last_price,
    change_pct: hit.change_pct,
    ...(row.volume !== undefined ? { volume: hit.volume } : {}),
  };
}
