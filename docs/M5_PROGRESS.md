# M5 Implementation Progress

**Updated:** 2026-08-01  
**Status:** AI research assistant shell runnable (RAG + citations + streaming)

## Delivered

| Item | Status |
|------|--------|
| `research_chunks` FTS corpus (news + filing stubs) | Done |
| Sessions / messages persistence | Done |
| `POST /api/v1/research/chat` (JSON + citations) | Done |
| `POST /api/v1/research/chat/stream` (SSE) | Done |
| Live plane gate (no silent demo RAG) | Done |
| Optional `workers/ai` FastAPI synthesizer (ADR-0003) | Done |
| Gateway SSE streaming proxy | Done |
| `/terminal/research` chat UI + nav | Done |
| OpenAPI stubs + `scripts/wsl-smoke-m5.sh` | Done |

## Plane rules

- **Demo / sandbox:** keyword/FTS over curated chunks; local or worker synthesizer; citations required.
- **Live:** refuses searching/citing demo corpus.

## Optional worker

```bash
cd workers/ai && pip install -r requirements.txt
uvicorn app:app --port 8090
export BHISHMA_AI_WORKER_URL=http://127.0.0.1:8090
```

## Backlog

- pgvector dense embeddings (FTS + token RAG remains)
- Full LangGraph multi-step / MCP tool mesh
- ~~Transcripts + verify node~~ → done in completion pass
