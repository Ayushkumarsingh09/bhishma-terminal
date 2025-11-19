"use client";

import type { OhlcBar } from "@/lib/api";
import { CandlestickSeries, ColorType, createChart, type UTCTimestamp } from "lightweight-charts";
import { useEffect, useRef } from "react";

const TERMINAL = {
  bg: "#121821",
  text: "#8b9bb0",
  grid: "#1e2a38",
  border: "#1e2a38",
  up: "#3ecf8e",
  down: "#f07178",
};

function toChartTime(time: string): UTCTimestamp {
  const day = time.slice(0, 10);
  return Math.floor(Date.parse(`${day}T00:00:00Z`) / 1000) as UTCTimestamp;
}

type PriceChartProps = {
  bars: OhlcBar[];
  ariaLabel: string;
  height?: number;
};

export function PriceChart({ bars, ariaLabel, height = 320 }: PriceChartProps) {
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const el = containerRef.current;
    if (!el || bars.length === 0) return;

    const chart = createChart(el, {
      width: el.clientWidth,
      height,
      layout: {
        background: { type: ColorType.Solid, color: TERMINAL.bg },
        textColor: TERMINAL.text,
        fontFamily: "var(--font-plex-mono, Consolas, monospace)",
        fontSize: 11,
      },
      grid: {
        vertLines: { color: TERMINAL.grid },
        horzLines: { color: TERMINAL.grid },
      },
      rightPriceScale: { borderColor: TERMINAL.border },
      timeScale: { borderColor: TERMINAL.border, timeVisible: true },
      crosshair: {
        vertLine: { color: "#3d9cf0", labelBackgroundColor: "#1e2a38" },
        horzLine: { color: "#3d9cf0", labelBackgroundColor: "#1e2a38" },
      },
    });

    const series = chart.addSeries(CandlestickSeries, {
      upColor: TERMINAL.up,
      downColor: TERMINAL.down,
      borderUpColor: TERMINAL.up,
      borderDownColor: TERMINAL.down,
      wickUpColor: TERMINAL.up,
      wickDownColor: TERMINAL.down,
    });

    series.setData(
      bars.map((b) => ({
        time: toChartTime(b.time),
        open: b.open,
        high: b.high,
        low: b.low,
        close: b.close,
      })),
    );

    chart.timeScale().fitContent();

    const ro = new ResizeObserver(() => {
      chart.applyOptions({ width: el.clientWidth });
    });
    ro.observe(el);

    return () => {
      ro.disconnect();
      chart.remove();
    };
  }, [bars, height]);

  if (bars.length === 0) {
    return (
      <div
        className="flex items-center justify-center border border-dashed border-terminal-border bg-terminal-panel px-4 py-16 text-sm text-terminal-muted"
        role="img"
        aria-label={`${ariaLabel}: no price history available`}
      >
        Price history unavailable for this symbol on the demo plane.
      </div>
    );
  }

  return (
    <div
      ref={containerRef}
      className="w-full border border-terminal-border bg-terminal-panel"
      role="img"
      aria-label={ariaLabel}
      style={{ height }}
    />
  );
}
