"use client";

import { FormEvent, useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { login } from "@/lib/api";
import { useSession } from "@/lib/session";

export default function LoginPage() {
  const router = useRouter();
  const setSession = useSession((s) => s.setSession);
  const token = useSession((s) => s.token);
  const hasHydrated = useSession((s) => s.hasHydrated);

  useEffect(() => {
    if (hasHydrated && token) {
      router.replace("/terminal");
    }
  }, [hasHydrated, token, router]);
  const [email, setEmail] = useState("demo@bhishma.local");
  const [password, setPassword] = useState("BhishmaDemo!23");
  const [error, setError] = useState<string | null>(null);
  const [pending, setPending] = useState(false);

  async function onSubmit(e: FormEvent) {
    e.preventDefault();
    setPending(true);
    setError(null);
    try {
      const res = await login(email, password);
      setSession(res.access_token, res.user);
      router.replace("/terminal");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Login failed");
    } finally {
      setPending(false);
    }
  }

  if (!hasHydrated) {
    return (
      <main className="grid min-h-screen place-items-center text-terminal-muted">
        Loading session…
      </main>
    );
  }

  if (token) {
    return (
      <main className="grid min-h-screen place-items-center text-terminal-muted">
        Redirecting to terminal…
      </main>
    );
  }

  return (
    <main className="relative grid min-h-screen place-items-center px-4">
      <div className="absolute inset-0 bg-[linear-gradient(rgba(30,42,56,0.35)_1px,transparent_1px),linear-gradient(90deg,rgba(30,42,56,0.35)_1px,transparent_1px)] bg-[size:48px_48px] opacity-40" />
      <form
        onSubmit={onSubmit}
        className="relative w-full max-w-md border border-terminal-border bg-terminal-panel/90 p-8 shadow-panel backdrop-blur"
      >
        <p className="font-mono text-xs uppercase tracking-[0.24em] text-terminal-accent">
          Bhishma Terminal
        </p>
        <h1 className="mt-3 font-display text-3xl font-semibold tracking-tight">Sign in</h1>
        <p className="mt-2 text-sm text-terminal-muted">
          Institutional demo tenant. Credentials are for the <span className="text-terminal-warn">DEMO</span>{" "}
          data plane only.
        </p>

        <label className="mt-8 block text-xs uppercase tracking-wide text-terminal-muted">
          Email
          <input
            className="mt-2 w-full border border-terminal-border bg-terminal-bg px-3 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            autoComplete="username"
            required
          />
        </label>

        <label className="mt-4 block text-xs uppercase tracking-wide text-terminal-muted">
          Password
          <input
            type="password"
            className="mt-2 w-full border border-terminal-border bg-terminal-bg px-3 py-2 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            autoComplete="current-password"
            required
          />
        </label>

        {error ? (
          <p className="mt-4 border border-terminal-down/40 bg-terminal-down/10 px-3 py-2 text-sm text-terminal-down">
            {error}
          </p>
        ) : null}

        <button
          type="submit"
          disabled={pending}
          className="mt-6 w-full bg-terminal-accent px-4 py-2.5 text-sm font-semibold text-terminal-bg transition hover:brightness-110 disabled:opacity-60"
        >
          {pending ? "Authenticating…" : "Enter terminal"}
        </button>
      </form>
    </main>
  );
}
