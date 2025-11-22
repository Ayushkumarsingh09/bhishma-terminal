"use client";

import { FormEvent, useEffect, useRef, useState } from "react";
import {
  fetchResearchSession,
  listResearchSessions,
  researchChatStream,
  type ResearchCitation,
  type ResearchMessage,
  type ResearchSession,
} from "@/lib/api";
import { useSession } from "@/lib/session";

type UiMessage = {
  id: string;
  role: "user" | "assistant";
  content: string;
  citations?: ResearchCitation[];
};

export default function ResearchPage() {
  const token = useSession((s) => s.token);
  const [sessions, setSessions] = useState<ResearchSession[]>([]);
  const [sessionId, setSessionId] = useState<string | undefined>();
  const [messages, setMessages] = useState<UiMessage[]>([]);
  const [input, setInput] = useState("What are the key AI and risk themes for AAPL?");
  const [ticker, setTicker] = useState("AAPL");
  const [notice, setNotice] = useState<string | null>(null);
  const [plane, setPlane] = useState<string>("—");
  const [error, setError] = useState<string | null>(null);
  const [streaming, setStreaming] = useState(false);
  const bottomRef = useRef<HTMLDivElement | null>(null);

  async function refreshSessions(select?: string) {
    if (!token) return;
    const list = await listResearchSessions(token);
    setSessions(list);
    const next = select ?? sessionId ?? list[0]?.id;
    if (next) {
      setSessionId(next);
      const detail = await fetchResearchSession(token, next);
      setPlane(detail.data_plane);
      setMessages(
        detail.messages.map((m: ResearchMessage) => ({
          id: m.id,
          role: m.role === "assistant" ? "assistant" : "user",
          content: m.content,
          citations: m.citations,
        })),
      );
    }
  }

  useEffect(() => {
    if (!token) return;
    refreshSessions().catch((err) => setError(err instanceof Error ? err.message : "Load failed"));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [token]);

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages, streaming]);

  async function onSelect(id: string) {
    if (!token) return;
    setSessionId(id);
    setError(null);
    try {
      const detail = await fetchResearchSession(token, id);
      setPlane(detail.data_plane);
      setMessages(
        detail.messages.map((m) => ({
          id: m.id,
          role: m.role === "assistant" ? "assistant" : "user",
          content: m.content,
          citations: m.citations,
        })),
      );
    } catch (err) {
      setError(err instanceof Error ? err.message : "Load failed");
    }
  }

  async function onSend(e: FormEvent) {
    e.preventDefault();
    if (!token || !input.trim() || streaming) return;
    setError(null);
    const userText = input.trim();
    setInput("");
    const userId = `u-${Date.now()}`;
    const assistantId = `a-${Date.now()}`;
    setMessages((prev) => [
      ...prev,
      { id: userId, role: "user", content: userText },
      { id: assistantId, role: "assistant", content: "" },
    ]);
    setStreaming(true);

    try {
      await researchChatStream(
        token,
        {
          message: userText,
          session_id: sessionId,
          ticker: ticker.trim() || undefined,
        },
        (event, data) => {
          if (event === "meta" && data && typeof data === "object") {
            const meta = data as {
              session_id?: string;
              notice?: string;
              data_plane?: string;
              citations?: ResearchCitation[];
            };
            if (meta.session_id) setSessionId(meta.session_id);
            if (meta.notice) setNotice(meta.notice);
            if (meta.data_plane) setPlane(meta.data_plane);
            if (meta.citations) {
              setMessages((prev) =>
                prev.map((m) => (m.id === assistantId ? { ...m, citations: meta.citations } : m)),
              );
            }
          }
          if (event === "token" && data && typeof data === "object") {
            const t = (data as { t?: string }).t ?? "";
            setMessages((prev) =>
              prev.map((m) => (m.id === assistantId ? { ...m, content: m.content + t } : m)),
            );
          }
        },
      );
      await listResearchSessions(token).then(setSessions);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Chat failed");
      setMessages((prev) => prev.filter((m) => m.id !== assistantId));
    } finally {
      setStreaming(false);
    }
  }

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Research</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {plane}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          {notice ?? "RAG over demo filings/news with citations. Optional AI worker via BHISHMA_AI_WORKER_URL."}
        </p>
      </header>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}

      <div className="grid gap-4 md:grid-cols-[220px_1fr]">
        <ul className="border border-terminal-border bg-terminal-panel">
          <li className="border-b border-terminal-border px-3 py-2 font-mono text-[10px] uppercase text-terminal-muted">
            Sessions
          </li>
          {sessions.map((s) => (
            <li key={s.id}>
              <button
                type="button"
                onClick={() => onSelect(s.id)}
                className={`w-full truncate px-3 py-2 text-left text-sm ${
                  sessionId === s.id ? "bg-terminal-bg text-terminal-accent" : "hover:bg-terminal-bg"
                }`}
              >
                {s.title}
              </button>
            </li>
          ))}
          {sessions.length === 0 ? (
            <li className="px-3 py-4 text-sm text-terminal-muted">No sessions yet.</li>
          ) : null}
        </ul>

        <section className="flex min-h-[480px] flex-col border border-terminal-border bg-terminal-panel">
          <div className="flex-1 space-y-3 overflow-y-auto px-4 py-3">
            {messages.map((m) => (
              <div key={m.id} className={m.role === "user" ? "text-right" : "text-left"}>
                <div
                  className={`inline-block max-w-[90%] whitespace-pre-wrap px-3 py-2 text-sm ${
                    m.role === "user"
                      ? "bg-terminal-accent/15 text-terminal-fg"
                      : "border border-terminal-border/80 bg-terminal-bg"
                  }`}
                >
                  {m.content || (streaming ? "…" : "")}
                </div>
                {m.citations && m.citations.length > 0 ? (
                  <ul className="mt-2 max-w-[90%] space-y-1 text-left font-mono text-[11px] text-terminal-muted">
                    {m.citations.map((c) => (
                      <li key={c.chunk_id} className="border-l-2 border-terminal-accent/40 pl-2">
                        [{c.source_type}
                        {c.ticker ? ` · ${c.ticker}` : ""}] {c.title}
                        <div className="opacity-80">{c.excerpt}</div>
                      </li>
                    ))}
                  </ul>
                ) : null}
              </div>
            ))}
            <div ref={bottomRef} />
          </div>

          <form onSubmit={onSend} className="flex flex-wrap gap-2 border-t border-terminal-border p-3">
            <input
              value={ticker}
              onChange={(e) => setTicker(e.target.value)}
              aria-label="Ticker filter"
              placeholder="Ticker"
              className="w-24 border border-terminal-border bg-terminal-bg px-2 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
            />
            <input
              value={input}
              onChange={(e) => setInput(e.target.value)}
              aria-label="Research question"
              placeholder="Ask about filings or news…"
              className="min-w-[200px] flex-1 border border-terminal-border bg-terminal-bg px-3 py-2 text-sm outline-none ring-terminal-accent focus:ring-1"
            />
            <button
              type="submit"
              disabled={streaming}
              className="bg-terminal-accent px-4 py-2 text-sm font-semibold text-terminal-bg disabled:opacity-50"
            >
              {streaming ? "Streaming…" : "Ask"}
            </button>
          </form>
        </section>
      </div>
    </div>
  );
}
