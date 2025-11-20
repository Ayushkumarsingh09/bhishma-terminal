"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";
import { TerminalShell } from "@/components/TerminalShell";
import { useSession } from "@/lib/session";

export default function TerminalLayout({ children }: { children: React.ReactNode }) {
  const router = useRouter();
  const token = useSession((s) => s.token);

  useEffect(() => {
    if (!token) {
      router.replace("/login");
    }
  }, [router, token]);

  if (!token) {
    return (
      <main className="grid min-h-screen place-items-center text-terminal-muted">
        Checking session…
      </main>
    );
  }

  return <TerminalShell>{children}</TerminalShell>;
}
