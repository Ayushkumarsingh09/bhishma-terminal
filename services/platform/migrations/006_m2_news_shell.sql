-- M2 news shell: curated demo headlines (BH-E034). Not a live wire feed.

CREATE TABLE IF NOT EXISTS demo_news (
    id UUID PRIMARY KEY,
    headline TEXT NOT NULL,
    summary TEXT NOT NULL DEFAULT '',
    source TEXT NOT NULL DEFAULT 'Bhishma Demo Wire',
    url TEXT,
    tickers TEXT[] NOT NULL DEFAULT '{}',
    published_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_demo_news_published ON demo_news (published_at DESC);
CREATE INDEX IF NOT EXISTS idx_demo_news_tickers ON demo_news USING GIN (tickers);

INSERT INTO demo_news (id, headline, summary, source, url, tickers, published_at) VALUES
(
  '01900000-0000-7000-8000-000000000301',
  'Apple expands on-device AI features across iPhone lineup',
  'Demo wire: Cupertino outlines incremental AI capabilities shipping with the next OS train. Not a real press release.',
  'Bhishma Demo Wire',
  'https://example.invalid/demo/aapl-ai',
  ARRAY['AAPL'],
  NOW() - INTERVAL '2 hours'
),
(
  '01900000-0000-7000-8000-000000000302',
  'Microsoft cloud backlog remains a focal point for enterprise buyers',
  'Demo wire: Analysts continue to track Azure growth commentary into the next print.',
  'Bhishma Demo Wire',
  'https://example.invalid/demo/msft-cloud',
  ARRAY['MSFT'],
  NOW() - INTERVAL '5 hours'
),
(
  '01900000-0000-7000-8000-000000000303',
  'NVIDIA supply chain chatter intensifies ahead of data-center cycle',
  'Demo wire: Channel checks (synthetic) highlight capacity allocation themes for AI accelerators.',
  'Bhishma Demo Wire',
  'https://example.invalid/demo/nvda-supply',
  ARRAY['NVDA'],
  NOW() - INTERVAL '8 hours'
),
(
  '01900000-0000-7000-8000-000000000304',
  'Megacap tech: weekend desk note on rates sensitivity',
  'Demo wire: Cross-asset note covering AAPL, MSFT, GOOGL, AMZN as duration proxies.',
  'Bhishma Demo Desk',
  'https://example.invalid/demo/megacap-rates',
  ARRAY['AAPL','MSFT','GOOGL','AMZN'],
  NOW() - INTERVAL '1 day'
),
(
  '01900000-0000-7000-8000-000000000305',
  'JPMorgan: deposit mix and NII outlook in focus',
  'Demo wire: Bank desk preview of key drivers into the next earnings window.',
  'Bhishma Demo Wire',
  'https://example.invalid/demo/jpm-nii',
  ARRAY['JPM'],
  NOW() - INTERVAL '30 hours'
),
(
  '01900000-0000-7000-8000-000000000306',
  'Energy complex: crude range trade keeps XOM on watchlists',
  'Demo wire: Macro note linking inventory prints to integrated oil equity positioning.',
  'Bhishma Demo Desk',
  'https://example.invalid/demo/xom-crude',
  ARRAY['XOM'],
  NOW() - INTERVAL '2 days'
),
(
  '01900000-0000-7000-8000-000000000307',
  'Shopify dual-listing reminder for symbology QA',
  'Demo wire: Internal note used to exercise ticker+MIC resolution and news tagging.',
  'Bhishma Demo Ops',
  'https://example.invalid/demo/shop-symbology',
  ARRAY['SHOP'],
  NOW() - INTERVAL '3 days'
)
ON CONFLICT (id) DO NOTHING;
