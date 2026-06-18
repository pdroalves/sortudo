import type {
  ApiLatestResponse,
  ApiHistoryResponse,
  ApiStatsResponse,
  ApiTicketResult,
  ApiGameInfo,
  GameType,
} from './types';

async function fetchJson<T>(url: string): Promise<T> {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`${res.status} ${res.statusText}`);
  return res.json();
}

export function fetchLatest(game: GameType) {
  return fetchJson<ApiLatestResponse>(`/api/latest/${game}`);
}

export function fetchHistory(game: GameType, page = 1, search?: string) {
  const params = new URLSearchParams({ page: String(page) });
  if (search) params.set('search', search);
  return fetchJson<ApiHistoryResponse>(`/api/history/${game}?${params}`);
}

export function fetchStats(game: GameType) {
  return fetchJson<ApiStatsResponse>(`/api/stats/${game}`);
}

export function fetchGameInfo(game: GameType) {
  return fetchJson<ApiGameInfo>(`/api/game/${game}`);
}

export async function checkTicket(
  gameType: GameType,
  contestId: number,
  numbers: number[],
): Promise<ApiTicketResult> {
  const res = await fetch('/api/check-ticket', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      game_type: gameType,
      contest_id: contestId,
      numbers,
    }),
  });
  if (!res.ok) throw new Error(`${res.status} ${res.statusText}`);
  return res.json();
}
