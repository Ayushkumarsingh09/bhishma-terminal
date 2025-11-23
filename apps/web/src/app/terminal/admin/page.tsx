"use client";

import { FormEvent, useEffect, useState } from "react";
import {
  createApiKey,
  fetchAdminFlags,
  fetchAdminRoles,
  fetchAdminUsers,
  patchAdminFlag,
  revokeApiKey,
  listApiKeys,
  type AdminFlag,
  type AdminRole,
  type AdminUser,
  type ApiKeyMeta,
} from "@/lib/api";
import { useSession } from "@/lib/session";

export default function AdminPage() {
  const token = useSession((s) => s.token);
  const plane = useSession((s) => s.user?.data_plane ?? "—");
  const [users, setUsers] = useState<AdminUser[]>([]);
  const [roles, setRoles] = useState<AdminRole[]>([]);
  const [flags, setFlags] = useState<AdminFlag[]>([]);
  const [keys, setKeys] = useState<ApiKeyMeta[]>([]);
  const [keyName, setKeyName] = useState("CI read key");
  const [createdSecret, setCreatedSecret] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function refresh() {
    if (!token) return;
    const [u, r, f, k] = await Promise.all([
      fetchAdminUsers(token),
      fetchAdminRoles(token),
      fetchAdminFlags(token),
      listApiKeys(token),
    ]);
    setUsers(u);
    setRoles(r);
    setFlags(f);
    setKeys(k);
  }

  useEffect(() => {
    if (!token) return;
    refresh().catch((err) =>
      setError(err instanceof Error ? err.message : "Admin APIs require Admin role"),
    );
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [token]);

  async function onToggle(flag: AdminFlag) {
    if (!token) return;
    setError(null);
    try {
      await patchAdminFlag(token, flag.key, !flag.enabled);
      await refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Flag update failed");
    }
  }

  async function onCreateKey(e: FormEvent) {
    e.preventDefault();
    if (!token) return;
    setError(null);
    setCreatedSecret(null);
    try {
      const created = await createApiKey(token, { name: keyName, scopes: ["read"] });
      setCreatedSecret(created.secret);
      await refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Key create failed");
    }
  }

  async function onRevoke(id: string) {
    if (!token) return;
    try {
      await revokeApiKey(token, id);
      await refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Revoke failed");
    }
  }

  return (
    <div className="space-y-4">
      <header className="border border-terminal-border bg-terminal-panel px-4 py-3">
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-xl font-semibold">Admin</h1>
          <span className="rounded border border-terminal-warn/50 bg-terminal-warn/10 px-2 py-0.5 font-mono text-[10px] uppercase tracking-[0.18em] text-terminal-warn">
            {plane}
          </span>
        </div>
        <p className="mt-1 text-sm text-terminal-muted">
          Users, roles, feature flags, API keys. Login as{" "}
          <span className="font-mono">admin@bhishma.local</span> / BhishmaDemo!23
        </p>
      </header>

      {error ? <p className="text-sm text-terminal-down">{error}</p> : null}
      {createdSecret ? (
        <p className="border border-terminal-accent/40 bg-terminal-accent/10 px-3 py-2 font-mono text-xs">
          API secret (copy now): {createdSecret}
        </p>
      ) : null}

      <div className="grid gap-4 lg:grid-cols-2">
        <section className="border border-terminal-border bg-terminal-panel px-4 py-3">
          <h2 className="font-semibold">Users</h2>
          <ul className="mt-2 space-y-2 text-sm">
            {users.map((u) => (
              <li key={u.id} className="flex justify-between gap-2 border-t border-terminal-border/50 pt-2">
                <div>
                  <div className="font-mono text-terminal-accent">{u.email}</div>
                  <div className="text-xs text-terminal-muted">{u.display_name}</div>
                </div>
                <div className="font-mono text-[10px] uppercase text-terminal-muted">
                  {u.roles.join(", ")}
                </div>
              </li>
            ))}
          </ul>
        </section>

        <section className="border border-terminal-border bg-terminal-panel px-4 py-3">
          <h2 className="font-semibold">Roles</h2>
          <ul className="mt-2 space-y-2 text-sm">
            {roles.map((r) => (
              <li key={r.id} className="border-t border-terminal-border/50 pt-2">
                <span className="font-mono text-terminal-accent">{r.name}</span>
                <div className="text-xs text-terminal-muted">{r.description}</div>
              </li>
            ))}
          </ul>
        </section>

        <section className="border border-terminal-border bg-terminal-panel px-4 py-3">
          <h2 className="font-semibold">Feature flags</h2>
          <ul className="mt-2 space-y-2 text-sm">
            {flags.map((f) => (
              <li key={f.id} className="flex items-center justify-between gap-2 border-t border-terminal-border/50 pt-2">
                <div>
                  <div className="font-mono text-xs">{f.key}</div>
                  <div className="text-xs text-terminal-muted">{f.description}</div>
                </div>
                <button
                  type="button"
                  onClick={() => onToggle(f)}
                  className={`border px-2 py-1 font-mono text-[10px] uppercase ${
                    f.enabled
                      ? "border-terminal-up/50 text-terminal-up"
                      : "border-terminal-border text-terminal-muted"
                  }`}
                >
                  {f.enabled ? "on" : "off"}
                </button>
              </li>
            ))}
          </ul>
        </section>

        <section className="border border-terminal-border bg-terminal-panel px-4 py-3">
          <h2 className="font-semibold">API keys</h2>
          <form onSubmit={onCreateKey} className="mt-2 flex flex-wrap gap-2">
            <input
              value={keyName}
              onChange={(e) => setKeyName(e.target.value)}
              className="flex-1 border border-terminal-border bg-terminal-bg px-2 py-1.5 font-mono text-sm outline-none ring-terminal-accent focus:ring-1"
            />
            <button type="submit" className="bg-terminal-accent px-3 py-1.5 text-sm font-semibold text-terminal-bg">
              Create
            </button>
          </form>
          <ul className="mt-3 space-y-2 text-sm">
            {keys.map((k) => (
              <li key={k.id} className="flex items-center justify-between gap-2 border-t border-terminal-border/50 pt-2">
                <div>
                  <div>{k.name}</div>
                  <div className="font-mono text-[10px] text-terminal-muted">
                    {k.key_prefix}… · {k.scopes.join(",")}
                    {k.revoked_at ? " · revoked" : ""}
                  </div>
                </div>
                {!k.revoked_at ? (
                  <button
                    type="button"
                    onClick={() => onRevoke(k.id)}
                    className="border border-terminal-border px-2 py-1 font-mono text-[10px] uppercase text-terminal-down"
                  >
                    Revoke
                  </button>
                ) : null}
              </li>
            ))}
          </ul>
        </section>
      </div>
    </div>
  );
}
