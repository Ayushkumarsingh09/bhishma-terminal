"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";
import { useSession } from "@/lib/session";

export default function HomePage() {
  const router = useRouter();
  const token = useSession((s) => s.token);

  useEffect(() => {
    router.replace(token ? "/terminal" : "/login");
  }, [router, token]);

  return (
    <main className="grid min-h-screen place-items-center text-terminal-muted">
      Loading Bhishma…
    </main>
  );
}
