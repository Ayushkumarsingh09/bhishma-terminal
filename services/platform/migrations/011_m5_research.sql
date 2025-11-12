-- M5 research assistant: retrieval corpus + chat persistence (ADR-0003).
-- Keyword/FTS retrieval first; embedding column reserved for later pgvector.

CREATE TABLE IF NOT EXISTS research_chunks (
    id UUID PRIMARY KEY,
    source_type TEXT NOT NULL,
    source_id UUID,
    ticker TEXT,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    data_plane TEXT NOT NULL DEFAULT 'demo',
    published_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_research_chunks_ticker ON research_chunks (ticker);
CREATE INDEX IF NOT EXISTS idx_research_chunks_fts
  ON research_chunks USING GIN (to_tsvector('english', coalesce(title, '') || ' ' || coalesce(body, '')));

CREATE TABLE IF NOT EXISTS research_sessions (
    id UUID PRIMARY KEY,
    org_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title TEXT NOT NULL DEFAULT 'Research',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_research_sessions_user ON research_sessions (user_id, updated_at DESC);

CREATE TABLE IF NOT EXISTS research_messages (
    id UUID PRIMARY KEY,
    session_id UUID NOT NULL REFERENCES research_sessions(id) ON DELETE CASCADE,
    role TEXT NOT NULL CHECK (role IN ('user', 'assistant', 'system')),
    content TEXT NOT NULL,
    citations JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_research_messages_session ON research_messages (session_id, created_at);

-- Seed corpus from demo news + filing stubs (not live wire).
INSERT INTO research_chunks (id, source_type, source_id, ticker, title, body, data_plane, published_at) VALUES
(
  '01900000-0000-7000-8000-000000000701',
  'news',
  '01900000-0000-7000-8000-000000000301',
  'AAPL',
  'Apple expands on-device AI features across iPhone lineup',
  'Demo wire: Cupertino outlines incremental AI capabilities shipping with the next OS train. Themes: on-device inference, privacy positioning, incremental ASP support. Not a real press release.',
  'demo',
  NOW() - INTERVAL '2 hours'
),
(
  '01900000-0000-7000-8000-000000000702',
  'news',
  '01900000-0000-7000-8000-000000000302',
  'MSFT',
  'Microsoft cloud backlog remains a focal point for enterprise buyers',
  'Demo wire: Analysts continue to track Azure growth commentary into the next print. Themes: cloud backlog conversion, AI attach rates, enterprise IT budgets.',
  'demo',
  NOW() - INTERVAL '5 hours'
),
(
  '01900000-0000-7000-8000-000000000703',
  'news',
  '01900000-0000-7000-8000-000000000303',
  'NVDA',
  'NVIDIA supply chain chatter intensifies ahead of data-center cycle',
  'Demo wire: Channel checks (synthetic) highlight capacity allocation themes for AI accelerators. Themes: GPU supply, data-center CapEx, hyperscaler demand.',
  'demo',
  NOW() - INTERVAL '8 hours'
),
(
  '01900000-0000-7000-8000-000000000704',
  'filing',
  '01900000-0000-7000-8000-000000000401',
  'AAPL',
  'Apple Inc. Form 10-K (demo metadata)',
  'Demo filing stub 10-K: risk factors include supply chain concentration, regulatory scrutiny of app distribution, and competition in consumer electronics. Revenue concentration in iPhone remains material. Not a SEC download.',
  'demo',
  '2024-11-01'::timestamptz
),
(
  '01900000-0000-7000-8000-000000000705',
  'filing',
  '01900000-0000-7000-8000-000000000402',
  'AAPL',
  'Apple Inc. Form 10-Q (demo metadata)',
  'Demo filing stub 10-Q: services mix and installed base monetization discussed as structural offsets to hardware cycles. Gross margin commentary is illustrative only.',
  'demo',
  '2025-02-01'::timestamptz
),
(
  '01900000-0000-7000-8000-000000000706',
  'news',
  '01900000-0000-7000-8000-000000000304',
  NULL,
  'Megacap tech: weekend desk note on rates sensitivity',
  'Demo wire: Cross-asset note covering AAPL, MSFT, GOOGL, AMZN as duration proxies. Themes: discount rates, multiple compression risk, earnings duration.',
  'demo',
  NOW() - INTERVAL '1 day'
),
(
  '01900000-0000-7000-8000-000000000707',
  'news',
  '01900000-0000-7000-8000-000000000305',
  'JPM',
  'JPMorgan: deposit mix and NII outlook in focus',
  'Demo wire: Bank desk preview of key drivers into the next earnings window. Themes: net interest income, deposit beta, credit costs.',
  'demo',
  NOW() - INTERVAL '12 hours'
)
ON CONFLICT (id) DO NOTHING;
