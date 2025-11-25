"""Bhishma AI worker (ADR-0003) — optional synthesis backend for research RAG.

Platform remains AuthZ + corpus SoR. This worker only rewrites grounded chunks.
Set OPENAI_API_KEY to use OpenAI; otherwise returns a deterministic template.
"""

from __future__ import annotations

import os
from typing import Optional

from fastapi import FastAPI
from pydantic import BaseModel, Field

app = FastAPI(title="bhishma-ai-worker", version="0.1.0")


class Chunk(BaseModel):
    title: str
    body: str
    source_type: str
    ticker: Optional[str] = None


class SynthesizeIn(BaseModel):
    query: str
    chunks: list[Chunk] = Field(default_factory=list)


class SynthesizeOut(BaseModel):
    answer: str
    provider: str


@app.get("/health")
def health() -> dict:
    return {"status": "ok", "service": "bhishma-ai-worker"}


def _template_answer(query: str, chunks: list[Chunk]) -> str:
    if not chunks:
        return (
            f"No grounded chunks for “{query}”. "
            "Platform retrieval returned an empty set."
        )
    lines = [
        "Research brief (AI worker template — not investment advice):",
        "",
        f"Query: {query}",
        "",
        "Grounded points:",
    ]
    for i, c in enumerate(chunks, start=1):
        tick = c.ticker or "MULTI"
        snippet = c.body[:180]
        lines.append(f"{i}. [{tick} / {c.source_type}] {c.title} — {snippet}")
    lines.append("")
    lines.append(
        "Verify numeric claims against platform statements/valuation APIs before use."
    )
    return "\n".join(lines)


def _openai_answer(query: str, chunks: list[Chunk]) -> Optional[str]:
    api_key = os.environ.get("OPENAI_API_KEY", "").strip()
    if not api_key:
        return None
    try:
        from urllib import request
        import json

        context = "\n\n".join(
            f"[{c.source_type} {c.ticker or ''}] {c.title}\n{c.body}" for c in chunks
        )
        payload = {
            "model": os.environ.get("BHISHMA_OPENAI_MODEL", "gpt-4o-mini"),
            "messages": [
                {
                    "role": "system",
                    "content": (
                        "You are Bhishma research assistant. Answer ONLY from the provided "
                        "chunks. Cite titles inline. Say if evidence is thin. Not investment advice."
                    ),
                },
                {
                    "role": "user",
                    "content": f"Query: {query}\n\nChunks:\n{context}",
                },
            ],
            "temperature": 0.2,
        }
        req = request.Request(
            "https://api.openai.com/v1/chat/completions",
            data=json.dumps(payload).encode(),
            headers={
                "Authorization": f"Bearer {api_key}",
                "Content-Type": "application/json",
            },
            method="POST",
        )
        with request.urlopen(req, timeout=30) as resp:
            data = json.loads(resp.read().decode())
        return data["choices"][0]["message"]["content"]
    except Exception:
        return None


@app.post("/v1/synthesize", response_model=SynthesizeOut)
def synthesize(body: SynthesizeIn) -> SynthesizeOut:
    openai = _openai_answer(body.query, body.chunks)
    if openai:
        return SynthesizeOut(answer=openai, provider="openai")
    return SynthesizeOut(
        answer=_template_answer(body.query, body.chunks),
        provider="template",
    )
