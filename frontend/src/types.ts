export type GameType = 'megasena' | 'lotofacil';

export interface NumberDisplay {
  number: string;
  matched: boolean;
}

export interface LatestResultView {
  contest_id: number;
  draw_date: string;
  numbers: string[];
  prize_6_hits: string;
  winners_6_hits: number;
  accumulated: boolean;
  next_prize_estimate: string;
}

export interface ResultView {
  contest_id: number;
  draw_date: string;
  numbers: string[];
  prize_6_hits: string;
  winners_6_hits: number;
  accumulated: boolean;
}

export interface HeatmapItem {
  number: string;
  count: number;
  intensity: number;
  intensity_pct: number;
}

export interface PairItem {
  num1: string;
  num2: string;
  count: number;
}

export interface NumberFrequency {
  number: number;
  count: number;
  percentage: number;
}

export interface ColdNumber {
  number: number;
  contests_since_last: number;
  last_contest: number;
}

export interface StatisticsSummary {
  total_contests: number;
  most_frequent: NumberFrequency[];
  least_frequent: NumberFrequency[];
  coldest_numbers: ColdNumber[];
  hottest_numbers: NumberFrequency[];
  even_odd_ratio: [number, number];
  high_low_ratio: [number, number];
}

export interface ApiLatestResponse {
  game_type: string;
  is_loading: boolean;
  latest_result: LatestResultView | null;
  next_draw_date: string;
  days_until_draw: number;
}

export interface ApiHistoryResponse {
  game_type: string;
  results: ResultView[];
  current_page: number;
  total_pages: number;
  total_results: number;
}

export interface ApiStatsResponse {
  game_type: string;
  max_number: number;
  summary: StatisticsSummary | null;
  heatmap: HeatmapItem[];
  top_pairs: PairItem[];
}

export interface ApiCheckTicketResponse {
  contest_id: number;
  draw_date: string;
  winning_numbers: NumberDisplay[];
  ticket_numbers: NumberDisplay[];
  match_count: number;
}

export interface ApiTicketResult {
  result: ApiCheckTicketResponse | null;
  saved: boolean;
  message: string | null;
  error: string | null;
}

export interface ApiGameInfo {
  game_type: string;
  display_name: string;
  min_number: number;
  max_number: number;
  numbers_per_draw: number;
  min_ticket_numbers: number;
  max_ticket_numbers: number;
}

export function gameDisplayName(game: GameType): string {
  return game === 'megasena' ? 'Mega-Sena' : 'LotoFácil';
}
