import { useEffect, useState } from 'react';
import { useParams, useSearchParams } from 'react-router-dom';
import { Card, Spinner, Input, Button } from '@heroui/react';
import { fetchHistory } from '../api';
import type { ApiHistoryResponse, GameType } from '../types';
import LotteryBall from '../components/LotteryBall';

export default function History() {
  const { game } = useParams<{ game: string }>();
  const gameType = (game || 'megasena') as GameType;
  const [searchParams, setSearchParams] = useSearchParams();
  const [data, setData] = useState<ApiHistoryResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [searchInput, setSearchInput] = useState(searchParams.get('search') || '');

  const page = Number(searchParams.get('page') || '1');
  const search = searchParams.get('search') || undefined;

  useEffect(() => {
    setLoading(true);
    fetchHistory(gameType, page, search)
      .then(setData)
      .catch(() => setData(null))
      .finally(() => setLoading(false));
  }, [gameType, page, search]);

  function handleSearch(e: React.FormEvent) {
    e.preventDefault();
    const params: Record<string, string> = {};
    if (searchInput.trim()) params.search = searchInput.trim();
    setSearchParams(params);
  }

  function goToPage(p: number) {
    const params: Record<string, string> = { page: String(p) };
    if (search) params.search = search;
    setSearchParams(params);
  }

  return (
    <div className="max-w-5xl mx-auto p-6 space-y-6">
      <h1 className="text-3xl font-bold text-gray-800">Histórico de Resultados</h1>

      <form onSubmit={handleSearch} className="flex gap-2">
        <Input
          className="flex-1"
          placeholder="Buscar por número do concurso ou números sorteados..."
          value={searchInput}
          onChange={(e) => setSearchInput(e.target.value)}
        />
        <Button type="submit" variant="primary">Buscar</Button>
        {search && (
          <Button
            variant="outline"
            onPress={() => {
              setSearchInput('');
              setSearchParams({});
            }}
          >
            Limpar
          </Button>
        )}
      </form>

      {loading ? (
        <div className="flex justify-center py-12">
          <Spinner size="lg" />
        </div>
      ) : !data || data.results.length === 0 ? (
        <Card>
          <Card.Content className="p-8 text-center text-gray-500">
            {search ? `Nenhum resultado encontrado para "${search}"` : 'Nenhum resultado disponível'}
          </Card.Content>
        </Card>
      ) : (
        <>
          <p className="text-sm text-gray-500">
            {data.total_results} resultado{data.total_results !== 1 ? 's' : ''} encontrado{data.total_results !== 1 ? 's' : ''}
          </p>

          <div className="space-y-3">
            {data.results.map((r) => (
              <Card key={r.contest_id} className="overflow-hidden hover:shadow-md transition-shadow">
                <Card.Content className="p-4">
                  <div className="flex flex-col sm:flex-row sm:items-center gap-4">
                    <div className="flex-shrink-0 min-w-[140px]">
                      <p className="font-bold text-gray-800">Concurso {r.contest_id}</p>
                      <p className="text-sm text-gray-500">{r.draw_date}</p>
                    </div>
                    <div className="flex flex-wrap gap-2 flex-1">
                      {r.numbers.map((num, i) => (
                        <LotteryBall key={i} number={num} size="sm" />
                      ))}
                    </div>
                    <div className="text-right flex-shrink-0">
                      <p className="text-sm font-medium text-gray-700">{r.prize_6_hits || '—'}</p>
                      {r.accumulated && (
                        <span className="text-xs text-amber-600 font-medium">Acumulou</span>
                      )}
                    </div>
                  </div>
                </Card.Content>
              </Card>
            ))}
          </div>

          {data.total_pages > 1 && (
            <div className="flex items-center justify-center gap-2 pt-4">
              <Button
                size="sm"
                variant="outline"
                isDisabled={page <= 1}
                onPress={() => goToPage(page - 1)}
              >
                Anterior
              </Button>
              <span className="text-sm text-gray-600 px-4">
                Página {data.current_page} de {data.total_pages}
              </span>
              <Button
                size="sm"
                variant="outline"
                isDisabled={page >= data.total_pages}
                onPress={() => goToPage(page + 1)}
              >
                Próxima
              </Button>
            </div>
          )}
        </>
      )}
    </div>
  );
}
