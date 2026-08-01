# Platform Completion Pass

**Updated:** 2026-08-01  
**Status:** Implementable backlog closed for M1–M8 shells

## Closed in this pass

| Area | Delivered |
|------|-----------|
| M4 | `demo_daily_returns`, performance path, equal-weight rebalance |
| M5 | Earnings transcripts API, numeric verify node vs SoR quotes |
| M6 | LBO yearly debt schedule, fairness **inputs pack** (not legal FO) |
| M7 | PPTX company brief, gateway + platform API-key Bearer auth |
| M8 | Implied vol solver, macro series shell + UI |

## Still external / licensing (cannot ship in-repo alone)

- Live OPRA / TRACE / FRED production redistribution entitlements
- Real private-markets licensed datasets (PitchBook-class)
- Production LLM spend / managed LangGraph clusters
- Pen-test / SOC2 evidence packs against a real staging org

Those require vendor contracts and environment secrets (`BHISHMA_LIVE_*`, `OPENAI_API_KEY`, etc.), not more demo scaffolding.

## Smoke

```bash
bash scripts/wsl-smoke-complete.sh
```

## Public portfolio packaging

- GitHub Pages live site
- Diagram + module + ops documentation published
- Instruction / master-prompt markdown retained locally only
