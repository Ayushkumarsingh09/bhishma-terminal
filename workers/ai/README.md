# Bhishma AI worker

Optional Python synthesis service for M5 research (ADR-0003).

```bash
cd workers/ai
python -m venv .venv
source .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
uvicorn app:app --host 0.0.0.0 --port 8090
```

Point platform at the worker:

```bash
export BHISHMA_AI_WORKER_URL=http://127.0.0.1:8090
```

Optional: `OPENAI_API_KEY` for real LLM synthesis; otherwise deterministic template.
