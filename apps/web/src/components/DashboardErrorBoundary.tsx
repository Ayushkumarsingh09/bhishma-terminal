"use client";

import { Component, type ErrorInfo, type ReactNode } from "react";

type Props = { children: ReactNode; fallbackTitle?: string };
type State = { error: Error | null };

export class DashboardErrorBoundary extends Component<Props, State> {
  state: State = { error: null };

  static getDerivedStateFromError(error: Error): State {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error("[DashboardErrorBoundary]", error, info.componentStack);
  }

  render() {
    if (this.state.error) {
      return (
        <div
          role="alert"
          className="border border-terminal-down/40 bg-terminal-down/10 px-4 py-6"
        >
          <h2 className="font-display text-lg font-semibold text-terminal-text">
            {this.props.fallbackTitle ?? "Dashboard unavailable"}
          </h2>
          <p className="mt-2 text-sm text-terminal-muted">
            Something went wrong rendering this view. Demo data may be temporarily unavailable — refresh or
            try again later.
          </p>
          <p className="mt-3 font-mono text-xs text-terminal-down">{this.state.error.message}</p>
          <button
            type="button"
            className="mt-4 border border-terminal-border bg-terminal-panel px-3 py-2 text-sm text-terminal-text transition hover:bg-terminal-bg focus-visible:ring-2 focus-visible:ring-terminal-accent"
            onClick={() => this.setState({ error: null })}
          >
            Retry
          </button>
        </div>
      );
    }

    return this.props.children;
  }
}
