import { apiBase } from "@/lib/wsBase";

export type User = {
  id: string;
  org_id: string;
  email: string;
  display_name: string;
  roles: string[];
  data_plane: string;
};

export type LoginResponse = {
  access_token: string;
  token_type: string;
  expires_in: number;
  user: User;
};

export type QuoteCard = {
  ticker: string;
  name: string;
  last_price: string;
  change_pct: string;
  volume: number;
};

export type DashboardOverview = {
  data_plane: string;
  as_of: string;
  indices: QuoteCard[];
  top_gainers: QuoteCard[];
  top_losers: QuoteCard[];
  watchlist_preview: QuoteCard[];
  notice: string;
};

export type SearchHit = {
  id: string;
  ticker: string;
  name: string;
  exchange_mic: string;
  sector: string;
};

export type CompanyQuote = {
  last_price?: string;
  change_pct?: string;
  as_of?: string;
};

export type CompanyProfile = {
  id?: string;
  ticker: string;
  name?: string;
  exchange?: string;
  exchange_mic?: string;
  sector?: string;
  industry?: string;
  summary?: string;
  data_plane?: string;
  as_of?: string;
  quote?: CompanyQuote;
};

export type OhlcBar = {
  time: string;
  open: number;
  high: number;
  low: number;
  close: number;
  volume?: number;
};

export type HistoryRange = "1M" | "3M" | "6M" | "1Y" | "5Y" | "MAX";

async function parseError(res: Response): Promise<string> {
  try {
    const body = (await res.json()) as { detail?: string; title?: string };
    return body.detail ?? body.title ?? res.statusText;
  } catch {
    return res.statusText;
  }
}

export async function login(email: string, password: string): Promise<LoginResponse> {
  const res = await fetch(`${apiBase()}/api/v1/auth/login`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ email, password }),
  });
  if (!res.ok) {
    throw new Error(await parseError(res));
  }
  return res.json() as Promise<LoginResponse>;
}

export async function fetchMe(token: string): Promise<User> {
  const res = await fetch(`${apiBase()}/api/v1/auth/me`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) {
    throw new Error(await parseError(res));
  }
  return res.json() as Promise<User>;
}

export async function fetchDashboard(token: string): Promise<DashboardOverview> {
  const res = await fetch(`${apiBase()}/api/v1/dashboard/overview`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) {
    throw new Error(await parseError(res));
  }
  return res.json() as Promise<DashboardOverview>;
}

export type MarketQuote = {
  instrument_id: string;
  ticker: string;
  name: string;
  exchange_mic: string;
  last_price: string;
  change_pct: string;
  volume: number;
  as_of: string;
};

export type MarketQuotesResponse = {
  data_plane: string;
  source: string;
  notice: string;
  as_of: string;
  quotes: MarketQuote[];
};

export async function fetchMarketQuotes(
  token: string,
  ticker?: string,
): Promise<MarketQuotesResponse> {
  const qs = ticker ? `?ticker=${encodeURIComponent(ticker)}` : "";
  const res = await fetch(`${apiBase()}/api/v1/market/quotes${qs}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) {
    throw new Error(await parseError(res));
  }
  return res.json() as Promise<MarketQuotesResponse>;
}

export async function searchCompanies(token: string, q: string): Promise<SearchHit[]> {
  const res = await fetch(`${apiBase()}/api/v1/search?q=${encodeURIComponent(q)}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) {
    throw new Error(await parseError(res));
  }
  const body = (await res.json()) as { results: SearchHit[] };
  return body.results;
}

function numField(raw: Record<string, unknown>, ...keys: string[]): number | null {
  for (const key of keys) {
    const v = raw[key];
    if (v === undefined || v === null || v === "") continue;
    const n = Number(v);
    if (!Number.isNaN(n)) return n;
  }
  return null;
}

function timeField(raw: Record<string, unknown>): string | null {
  const v = raw.time ?? raw.date ?? raw.t ?? raw.timestamp;
  if (v === undefined || v === null) return null;
  if (typeof v === "number") {
    const sec = v > 1e12 ? Math.floor(v / 1000) : v;
    return new Date(sec * 1000).toISOString().slice(0, 10);
  }
  const s = String(v);
  if (/^\d{4}-\d{2}-\d{2}/.test(s)) return s.slice(0, 10);
  return s;
}

/** Normalizes API history payloads (array or wrapped) into chart-ready bars. */
export function normalizeHistoryBars(body: unknown): OhlcBar[] {
  const list = Array.isArray(body)
    ? body
    : body && typeof body === "object"
      ? ((body as { bars?: unknown; data?: unknown; points?: unknown }).bars ??
        (body as { data?: unknown }).data ??
        (body as { points?: unknown }).points)
      : null;

  if (!Array.isArray(list)) return [];

  const bars: OhlcBar[] = [];
  for (const item of list) {
    if (!item || typeof item !== "object") continue;
    const raw = item as Record<string, unknown>;
    const time = timeField(raw);
    const open = numField(raw, "open", "o");
    const high = numField(raw, "high", "h");
    const low = numField(raw, "low", "l");
    const close = numField(raw, "close", "c", "last");
    if (!time || open === null || high === null || low === null || close === null) continue;
    const volume = numField(raw, "volume", "v");
    bars.push({
      time,
      open,
      high,
      low,
      close,
      ...(volume !== null ? { volume } : {}),
    });
  }
  return bars.sort((a, b) => a.time.localeCompare(b.time));
}

export async function fetchCompany(token: string, tickerOrId: string): Promise<CompanyProfile> {
  const id = encodeURIComponent(tickerOrId);
  const res = await fetch(`${apiBase()}/api/v1/companies/${id}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) {
    throw new Error(await parseError(res));
  }
  return res.json() as Promise<CompanyProfile>;
}

export async function fetchCompanyHistory(
  token: string,
  tickerOrId: string,
  range: HistoryRange = "1Y",
): Promise<OhlcBar[]> {
  const id = encodeURIComponent(tickerOrId);
  const res = await fetch(
    `${apiBase()}/api/v1/companies/${id}/history?range=${encodeURIComponent(range)}`,
    { headers: { Authorization: `Bearer ${token}` } },
  );
  if (!res.ok) {
    throw new Error(await parseError(res));
  }
  const body: unknown = await res.json();
  return normalizeHistoryBars(body);
}

export type WatchlistSummary = {
  id: string;
  name: string;
  item_count: number;
  updated_at: string;
};

export type WatchlistItem = {
  instrument_id: string;
  ticker: string;
  name: string;
  exchange_mic: string;
  last_price?: string | null;
  change_pct?: string | null;
};

export async function listWatchlists(token: string): Promise<WatchlistSummary[]> {
  const res = await fetch(`${apiBase()}/api/v1/watchlists`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  const body = (await res.json()) as { watchlists: WatchlistSummary[] };
  return body.watchlists;
}

export async function createWatchlist(token: string, name: string): Promise<WatchlistSummary> {
  const res = await fetch(`${apiBase()}/api/v1/watchlists`, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${token}`,
      "Content-Type": "application/json",
    },
    body: JSON.stringify({ name }),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<WatchlistSummary>;
}

export async function fetchWatchlist(
  token: string,
  id: string,
): Promise<{ id: string; name: string; items: WatchlistItem[]; notice?: string }> {
  const res = await fetch(`${apiBase()}/api/v1/watchlists/${id}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ id: string; name: string; items: WatchlistItem[]; notice?: string }>;
}

export async function addWatchlistItem(token: string, watchlistId: string, ticker: string): Promise<void> {
  const res = await fetch(`${apiBase()}/api/v1/watchlists/${watchlistId}/items`, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${token}`,
      "Content-Type": "application/json",
    },
    body: JSON.stringify({ ticker }),
  });
  if (!res.ok) throw new Error(await parseError(res));
}

export type NewsItem = {
  id: string;
  headline: string;
  summary: string;
  source: string;
  url?: string | null;
  tickers: string[];
  published_at: string;
};

export type NewsResponse = {
  data_plane: string;
  notice: string;
  as_of: string;
  items: NewsItem[];
};

export async function fetchNews(
  token: string,
  opts?: { ticker?: string; limit?: number },
): Promise<NewsResponse> {
  const params = new URLSearchParams();
  if (opts?.ticker) params.set("ticker", opts.ticker);
  if (opts?.limit) params.set("limit", String(opts.limit));
  const qs = params.toString() ? `?${params}` : "";
  const res = await fetch(`${apiBase()}/api/v1/news${qs}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<NewsResponse>;
}

export type Filing = {
  id: string;
  instrument_id?: string | null;
  ticker?: string | null;
  cik: string;
  accession_number: string;
  form_type: string;
  filing_date: string;
  primary_document?: string | null;
  object_key?: string | null;
  source: string;
  data_plane: string;
  title: string;
};

export type FilingsResponse = {
  data_plane: string;
  notice: string;
  as_of: string;
  filings: Filing[];
};

export async function fetchFilings(
  token: string,
  opts?: { ticker?: string; form?: string; limit?: number },
): Promise<FilingsResponse> {
  const params = new URLSearchParams();
  if (opts?.ticker) params.set("ticker", opts.ticker);
  if (opts?.form) params.set("form", opts.form);
  if (opts?.limit) params.set("limit", String(opts.limit));
  const qs = params.toString() ? `?${params}` : "";
  const res = await fetch(`${apiBase()}/api/v1/filings${qs}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<FilingsResponse>;
}

export type StatementFact = {
  line_item: string;
  value: string;
  unit: string;
  period_end: string;
  fiscal_year: number;
  fiscal_period: string;
  statement: string;
};

export async function fetchCompanyStatements(
  token: string,
  tickerOrId: string,
  statement?: string,
): Promise<{ ticker: string; notice: string; facts: StatementFact[]; data_plane: string }> {
  const id = encodeURIComponent(tickerOrId);
  const qs = statement ? `?statement=${encodeURIComponent(statement)}` : "";
  const res = await fetch(`${apiBase()}/api/v1/companies/${id}/statements${qs}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{
    ticker: string;
    notice: string;
    facts: StatementFact[];
    data_plane: string;
  }>;
}

export type ScreenHit = {
  ticker: string;
  name: string;
  sector: string;
  revenue?: string | null;
  net_income?: string | null;
};

export async function screenCompanies(
  token: string,
  opts?: { sector?: string; min_revenue?: string },
): Promise<{ notice: string; results: ScreenHit[]; data_plane: string }> {
  const params = new URLSearchParams();
  if (opts?.sector) params.set("sector", opts.sector);
  if (opts?.min_revenue) params.set("min_revenue", opts.min_revenue);
  const qs = params.toString() ? `?${params}` : "";
  const res = await fetch(`${apiBase()}/api/v1/screen${qs}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ notice: string; results: ScreenHit[]; data_plane: string }>;
}

export type DcfInput = {
  fcf: string[];
  wacc: string;
  terminal_growth: string;
  net_debt: string;
  shares: string;
};

export type DcfResult = {
  enterprise_value: string;
  equity_value: string;
  value_per_share: string;
  terminal_value: string;
  pv_explicit: string;
  pv_terminal: string;
};

export async function runDcf(
  token: string,
  input: DcfInput,
): Promise<{ notice: string; result: DcfResult; data_plane: string }> {
  const res = await fetch(`${apiBase()}/api/v1/valuation/dcf`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: JSON.stringify(input),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ notice: string; result: DcfResult; data_plane: string }>;
}

export type SensitivityCell = {
  wacc: string;
  terminal_growth: string;
  value_per_share?: string | null;
  error?: string | null;
};

export async function runDcfSensitivity(
  token: string,
  body: { base: DcfInput; waccs: string[]; growths: string[] },
): Promise<{ notice: string; result: { cells: SensitivityCell[] } }> {
  const res = await fetch(`${apiBase()}/api/v1/valuation/dcf/sensitivity`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ notice: string; result: { cells: SensitivityCell[] } }>;
}

export type CompPeerInput = {
  ticker: string;
  enterprise_value: string;
  revenue: string;
  ebitda?: string;
  net_income?: string;
  equity_value?: string;
};

export type CompsResult = {
  peers: { ticker: string; ev_revenue?: string | null; ev_ebitda?: string | null; pe?: string | null }[];
  median_ev_revenue?: string | null;
  median_ev_ebitda?: string | null;
  median_pe?: string | null;
};

export async function runComps(
  token: string,
  peers: CompPeerInput[],
): Promise<{ notice: string; result: CompsResult }> {
  const res = await fetch(`${apiBase()}/api/v1/valuation/comps`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: JSON.stringify(peers),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ notice: string; result: CompsResult }>;
}

export function statementsExportUrl(ticker: string): string {
  return `${apiBase()}/api/v1/companies/${encodeURIComponent(ticker)}/statements/export.xlsx`;
}

export type ResearchCitation = {
  chunk_id: string;
  source_type: string;
  source_id?: string | null;
  ticker?: string | null;
  title: string;
  excerpt: string;
};

export type ResearchSession = {
  id: string;
  title: string;
  updated_at: string;
};

export type ResearchMessage = {
  id: string;
  role: string;
  content: string;
  citations: ResearchCitation[];
  created_at: string;
};

export async function listResearchSessions(token: string): Promise<ResearchSession[]> {
  const res = await fetch(`${apiBase()}/api/v1/research/sessions`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  const body = (await res.json()) as { sessions: ResearchSession[] };
  return body.sessions;
}

export async function fetchResearchSession(
  token: string,
  id: string,
): Promise<{ id: string; title: string; data_plane: string; messages: ResearchMessage[] }> {
  const res = await fetch(`${apiBase()}/api/v1/research/sessions/${id}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{
    id: string;
    title: string;
    data_plane: string;
    messages: ResearchMessage[];
  }>;
}

export type ResearchChatResult = {
  data_plane: string;
  notice: string;
  session_id: string;
  message_id: string;
  answer: string;
  citations: ResearchCitation[];
  synthesizer: string;
};

export async function researchChat(
  token: string,
  body: { message: string; session_id?: string; ticker?: string },
): Promise<ResearchChatResult> {
  const res = await fetch(`${apiBase()}/api/v1/research/chat`, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${token}`,
      "Content-Type": "application/json",
    },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<ResearchChatResult>;
}

export async function researchChatStream(
  token: string,
  body: { message: string; session_id?: string; ticker?: string },
  onEvent: (event: string, data: unknown) => void,
): Promise<void> {
  const res = await fetch(`${apiBase()}/api/v1/research/chat/stream`, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${token}`,
      "Content-Type": "application/json",
      Accept: "text/event-stream",
    },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(await parseError(res));
  if (!res.body) throw new Error("No stream body");

  const reader = res.body.getReader();
  const decoder = new TextDecoder();
  let buffer = "";
  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    buffer += decoder.decode(value, { stream: true });
    const parts = buffer.split("\n\n");
    buffer = parts.pop() ?? "";
    for (const part of parts) {
      let event = "message";
      let data = "";
      for (const line of part.split("\n")) {
        if (line.startsWith("event:")) event = line.slice(6).trim();
        if (line.startsWith("data:")) data += line.slice(5).trim();
      }
      if (!data) continue;
      try {
        onEvent(event, JSON.parse(data) as unknown);
      } catch {
        onEvent(event, data);
      }
    }
  }
}

export type PortfolioSummary = {
  id: string;
  name: string;
  base_ccy: string;
  holding_count: number;
  updated_at: string;
};

export type PortfolioHolding = {
  instrument_id: string;
  ticker: string;
  name: string;
  quantity: string;
  cost_basis: string;
  last_price?: string | null;
  market_value?: string | null;
  unrealized_pnl?: string | null;
  weight?: string | null;
};

export type PortfolioDetail = {
  id: string;
  name: string;
  base_ccy: string;
  data_plane: string;
  notice: string;
  as_of: string;
  total_market_value: string;
  total_cost: string;
  total_unrealized_pnl: string;
  holdings: PortfolioHolding[];
};

export async function listPortfolios(token: string): Promise<PortfolioSummary[]> {
  const res = await fetch(`${apiBase()}/api/v1/portfolios`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  const body = (await res.json()) as { portfolios: PortfolioSummary[] };
  return body.portfolios;
}

export async function createPortfolio(token: string, name: string): Promise<PortfolioSummary> {
  const res = await fetch(`${apiBase()}/api/v1/portfolios`, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${token}`,
      "Content-Type": "application/json",
    },
    body: JSON.stringify({ name }),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<PortfolioSummary>;
}

export async function fetchPortfolio(token: string, id: string): Promise<PortfolioDetail> {
  const res = await fetch(`${apiBase()}/api/v1/portfolios/${id}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<PortfolioDetail>;
}

export async function upsertPortfolioHolding(
  token: string,
  portfolioId: string,
  body: { ticker: string; quantity: string; cost_basis?: string },
): Promise<void> {
  const res = await fetch(`${apiBase()}/api/v1/portfolios/${portfolioId}/holdings`, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${token}`,
      "Content-Type": "application/json",
    },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(await parseError(res));
}

export type VarResult = {
  portfolio_value: string;
  var_abs: string;
  var_pct: string;
  confidence: string;
  observations: number;
};

export async function runPortfolioVar(
  token: string,
  portfolioId: string,
  confidence = "0.95",
): Promise<{ notice: string; result: VarResult; data_plane: string }> {
  const res = await fetch(`${apiBase()}/api/v1/portfolios/${portfolioId}/risk/var`, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${token}`,
      "Content-Type": "application/json",
    },
    body: JSON.stringify({ confidence }),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ notice: string; result: VarResult; data_plane: string }>;
}

export type StressRow = {
  scenario: string;
  pnl: string;
  portfolio_value_after: string;
};

export async function runPortfolioStress(
  token: string,
  portfolioId: string,
): Promise<{ notice: string; result: { portfolio_value: string; rows: StressRow[] }; data_plane: string }> {
  const res = await fetch(`${apiBase()}/api/v1/portfolios/${portfolioId}/risk/stress`, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${token}`,
      "Content-Type": "application/json",
    },
    body: JSON.stringify({}),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{
    notice: string;
    result: { portfolio_value: string; rows: StressRow[] };
    data_plane: string;
  }>;
}

export type Deal = {
  id: string;
  acquirer_name: string;
  acquirer_ticker?: string | null;
  target_name: string;
  target_ticker?: string | null;
  status: string;
  announced_date: string;
  closed_date?: string | null;
  deal_value: string;
  currency: string;
  consideration: string;
  sector?: string | null;
  ev_ebitda?: string | null;
  ev_revenue?: string | null;
  synopsis: string;
};

export async function fetchDeals(
  token: string,
  opts?: { status?: string; sector?: string },
): Promise<{ data_plane: string; notice: string; deals: Deal[] }> {
  const params = new URLSearchParams();
  if (opts?.status) params.set("status", opts.status);
  if (opts?.sector) params.set("sector", opts.sector);
  const qs = params.toString() ? `?${params}` : "";
  const res = await fetch(`${apiBase()}/api/v1/deals${qs}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ data_plane: string; notice: string; deals: Deal[] }>;
}

export type Ipo = {
  id: string;
  company_name: string;
  expected_ticker?: string | null;
  status: string;
  sector?: string | null;
  exchange?: string | null;
  filing_date?: string | null;
  expected_price_low?: string | null;
  expected_price_high?: string | null;
  shares_offered?: string | null;
  deal_size?: string | null;
  lead_underwriters: string[];
  synopsis: string;
};

export async function fetchIpos(
  token: string,
  opts?: { status?: string },
): Promise<{ data_plane: string; notice: string; ipos: Ipo[] }> {
  const params = new URLSearchParams();
  if (opts?.status) params.set("status", opts.status);
  const qs = params.toString() ? `?${params}` : "";
  const res = await fetch(`${apiBase()}/api/v1/ipo${qs}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ data_plane: string; notice: string; ipos: Ipo[] }>;
}

export type AccretionInput = {
  acquirer_net_income: string;
  acquirer_shares: string;
  target_net_income: string;
  offer_value: string;
  stock_pct: string;
  acquirer_share_price: string;
  synergies: string;
  tax_rate: string;
  debt_interest_rate: string;
};

export type AccretionResult = {
  acquirer_eps: string;
  combined_net_income: string;
  new_shares_issued: string;
  combined_shares: string;
  pro_forma_eps: string;
  accretion_pct: string;
  accretive: boolean;
  cash_financed: string;
  after_tax_interest: string;
};

export async function runAccretion(
  token: string,
  input: AccretionInput,
): Promise<{ notice: string; result: AccretionResult; data_plane: string }> {
  const res = await fetch(`${apiBase()}/api/v1/corpfin/accretion`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: JSON.stringify(input),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ notice: string; result: AccretionResult; data_plane: string }>;
}

export type LboInput = {
  entry_ebitda: string;
  entry_multiple: string;
  entry_debt: string;
  hold_years: string;
  ebitda_growth: string;
  annual_debt_paydown: string;
  exit_multiple: string;
};

export type LboResult = {
  entry_enterprise_value: string;
  entry_equity: string;
  exit_ebitda: string;
  exit_enterprise_value: string;
  exit_debt: string;
  exit_equity: string;
  moic: string;
  irr: string;
  hold_years: string;
};

export async function runLbo(
  token: string,
  input: LboInput,
): Promise<{ notice: string; result: LboResult; data_plane: string }> {
  const res = await fetch(`${apiBase()}/api/v1/corpfin/lbo`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: JSON.stringify(input),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ notice: string; result: LboResult; data_plane: string }>;
}

export type ReportJob = {
  id: string;
  report_type: string;
  title: string;
  status: string;
  object_key?: string | null;
  content_type?: string | null;
  byte_size?: number | null;
  error?: string | null;
  data_plane: string;
  created_at: string;
  completed_at?: string | null;
};

export async function listReports(
  token: string,
): Promise<{ data_plane: string; notice: string; jobs: ReportJob[] }> {
  const res = await fetch(`${apiBase()}/api/v1/reports`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ data_plane: string; notice: string; jobs: ReportJob[] }>;
}

export async function createReport(
  token: string,
  body: { ticker: string; report_type?: string },
): Promise<ReportJob> {
  const res = await fetch(`${apiBase()}/api/v1/reports`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<ReportJob>;
}

export function reportDownloadUrl(id: string): string {
  return `${apiBase()}/api/v1/reports/${id}/download`;
}

export type AdminUser = {
  id: string;
  email: string;
  display_name: string;
  roles: string[];
  is_active: boolean;
};

export type AdminRole = { id: string; name: string; description: string };
export type AdminFlag = { id: string; key: string; enabled: boolean; description: string };
export type ApiKeyMeta = {
  id: string;
  name: string;
  key_prefix: string;
  scopes: string[];
  created_at: string;
  last_used_at?: string | null;
  revoked_at?: string | null;
};

export async function fetchAdminUsers(token: string): Promise<AdminUser[]> {
  const res = await fetch(`${apiBase()}/api/v1/admin/users`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<AdminUser[]>;
}

export async function fetchAdminRoles(token: string): Promise<AdminRole[]> {
  const res = await fetch(`${apiBase()}/api/v1/admin/roles`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<AdminRole[]>;
}

export async function fetchAdminFlags(token: string): Promise<AdminFlag[]> {
  const res = await fetch(`${apiBase()}/api/v1/admin/feature-flags`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<AdminFlag[]>;
}

export async function patchAdminFlag(token: string, key: string, enabled: boolean): Promise<AdminFlag> {
  const res = await fetch(`${apiBase()}/api/v1/admin/feature-flags`, {
    method: "PATCH",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: JSON.stringify({ key, enabled }),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<AdminFlag>;
}

export async function listApiKeys(token: string): Promise<ApiKeyMeta[]> {
  const res = await fetch(`${apiBase()}/api/v1/admin/api-keys`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<ApiKeyMeta[]>;
}

export async function createApiKey(
  token: string,
  body: { name: string; scopes?: string[] },
): Promise<ApiKeyMeta & { secret: string }> {
  const res = await fetch(`${apiBase()}/api/v1/admin/api-keys`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<ApiKeyMeta & { secret: string }>;
}

export async function revokeApiKey(token: string, id: string): Promise<void> {
  const res = await fetch(`${apiBase()}/api/v1/admin/api-keys/${id}/revoke`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
}

export type OptionContract = {
  id: string;
  underlying: string;
  expiry: string;
  strike: string;
  option_type: string;
  bid?: string | null;
  ask?: string | null;
  last?: string | null;
  iv?: string | null;
  open_interest: number;
  volume: number;
};

export async function fetchOptionsChain(
  token: string,
  opts?: { ticker?: string },
): Promise<{ data_plane: string; notice: string; options: OptionContract[] }> {
  const params = new URLSearchParams();
  if (opts?.ticker) params.set("ticker", opts.ticker);
  const qs = params.toString() ? `?${params}` : "";
  const res = await fetch(`${apiBase()}/api/v1/options/chain${qs}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ data_plane: string; notice: string; options: OptionContract[] }>;
}

export type BlackScholesInput = {
  spot: string;
  strike: string;
  time_years: string;
  rate: string;
  dividend_yield: string;
  volatility: string;
  option_type: string;
};

export type BlackScholesResult = {
  price: string;
  delta: string;
  gamma: string;
  vega: string;
  theta: string;
  rho: string;
  d1: string;
  d2: string;
};

export async function runBlackScholes(
  token: string,
  input: BlackScholesInput,
): Promise<{ notice: string; result: BlackScholesResult; data_plane: string }> {
  const res = await fetch(`${apiBase()}/api/v1/options/bs`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: JSON.stringify(input),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ notice: string; result: BlackScholesResult; data_plane: string }>;
}

export type Bond = {
  id: string;
  isin: string;
  issuer: string;
  ticker?: string | null;
  coupon_rate: string;
  maturity: string;
  frequency: number;
  yield_rate: string;
  price: string;
  rating?: string | null;
  currency: string;
  sector?: string | null;
};

export async function fetchBonds(
  token: string,
  opts?: { sector?: string },
): Promise<{ data_plane: string; notice: string; bonds: Bond[] }> {
  const params = new URLSearchParams();
  if (opts?.sector) params.set("sector", opts.sector);
  const qs = params.toString() ? `?${params}` : "";
  const res = await fetch(`${apiBase()}/api/v1/fixed-income/bonds${qs}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ data_plane: string; notice: string; bonds: Bond[] }>;
}

export type BondDurationResult = {
  dirty_price: string;
  macaulay_duration: string;
  modified_duration: string;
  convexity: string;
};

export async function runBondDuration(
  token: string,
  input: {
    face: string;
    coupon_rate: string;
    yield_rate: string;
    years_to_maturity: string;
    frequency?: string;
  },
): Promise<{ notice: string; result: BondDurationResult; data_plane: string }> {
  const res = await fetch(`${apiBase()}/api/v1/fixed-income/duration`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: JSON.stringify(input),
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ notice: string; result: BondDurationResult; data_plane: string }>;
}

export type PrivateCompany = {
  id: string;
  name: string;
  sector?: string | null;
  country: string;
  stage?: string | null;
  last_valuation?: string | null;
  currency: string;
  description: string;
};

export type PrivateDeal = {
  id: string;
  company_id?: string | null;
  company_name: string;
  deal_type: string;
  announced_date?: string | null;
  amount?: string | null;
  currency: string;
  investors: string[];
  synopsis: string;
};

export async function fetchPrivateCompanies(
  token: string,
): Promise<{ data_plane: string; notice: string; companies: PrivateCompany[] }> {
  const res = await fetch(`${apiBase()}/api/v1/private-markets/companies`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{
    data_plane: string;
    notice: string;
    companies: PrivateCompany[];
  }>;
}

export async function fetchPrivateDeals(
  token: string,
): Promise<{ data_plane: string; notice: string; deals: PrivateDeal[] }> {
  const res = await fetch(`${apiBase()}/api/v1/private-markets/deals`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ data_plane: string; notice: string; deals: PrivateDeal[] }>;
}

export type MacroSeries = {
  series_id: string;
  title: string;
  frequency: string;
  unit: string;
  latest_value: string;
  as_of: string;
  source: string;
};

export async function fetchMacroSeries(
  token: string,
): Promise<{ data_plane: string; notice: string; series: MacroSeries[] }> {
  const res = await fetch(`${apiBase()}/api/v1/macro/series`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ data_plane: string; notice: string; series: MacroSeries[] }>;
}

export async function fetchMacroDetail(
  token: string,
  seriesId: string,
): Promise<{ observations: { date: string; value: string }[] }> {
  const res = await fetch(`${apiBase()}/api/v1/macro/series/${encodeURIComponent(seriesId)}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{ observations: { date: string; value: string }[] }>;
}

export async function runPortfolioRebalance(
  token: string,
  portfolioId: string,
): Promise<{ notice: string; result: { trades: { ticker: string; side: string; trade_value: string }[] } }> {
  const res = await fetch(`${apiBase()}/api/v1/portfolios/${portfolioId}/rebalance`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: "{}",
  });
  if (!res.ok) throw new Error(await parseError(res));
  return res.json() as Promise<{
    notice: string;
    result: { trades: { ticker: string; side: string; trade_value: string }[] };
  }>;
}

/** Ensure a default watchlist exists and add ticker. */
export async function addTickerToDefaultWatchlist(token: string, ticker: string): Promise<string> {
  let lists = await listWatchlists(token);
  if (lists.length === 0) {
    const created = await createWatchlist(token, "Primary");
    lists = [created];
  }
  const target = lists[0];
  await addWatchlistItem(token, target.id, ticker);
  return target.name;
}
