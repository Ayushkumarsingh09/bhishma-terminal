import { describe, expect, it } from "vitest";
import { wsBase } from "@/lib/wsBase";

describe("wsBase", () => {
  it("maps http to ws", () => {
    const prev = process.env.NEXT_PUBLIC_API_BASE_URL;
    process.env.NEXT_PUBLIC_API_BASE_URL = "http://localhost:8080";
    expect(wsBase()).toBe("ws://localhost:8080");
    process.env.NEXT_PUBLIC_API_BASE_URL = prev;
  });

  it("maps https to wss", () => {
    const prev = process.env.NEXT_PUBLIC_API_BASE_URL;
    process.env.NEXT_PUBLIC_API_BASE_URL = "https://api.example.com";
    expect(wsBase()).toBe("wss://api.example.com");
    process.env.NEXT_PUBLIC_API_BASE_URL = prev;
  });
});
