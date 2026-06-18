import { useEffect, useState } from 'react';
import { useParams } from 'react-router-dom';
import { Card, Chip, Spinner } from '@heroui/react';
import { fetchLatest } from '../api';
import type { ApiLatestResponse, GameType } from '../types';
import LotteryBall from '../components/LotteryBall';

const gameLabels: Record<GameType, string> = {
  megasena: 'Mega-Sena',
  lotofacil: 'LotoFácil',
};

const prizeLabels: Record<GameType, string> = {
  megasena: 'Prêmio Sena',
  lotofacil: 'Prêmio 15 acertos',
};

export default function Dashboard() {
  const { game } = useParams<{ game: string }>();
  const gameType = (game || 'megasena') as GameType;
  const [data, setData] = useState<ApiLatestResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setLoading(true);
    setError(null);
    fetchLatest(gameType)
      .then(setData)
      .catch((e) => setError(e.message))
      .finally(() => setLoading(false));
  }, [gameType]);

  if (loading) {
    return (
      <div className="flex items-center justify-center min-h-[60vh]">
        <Spinner size="lg" />
      </div>
    );
  }

  if (error) {
    return (
      <div className="max-w-4xl mx-auto p-6">
        <Card className="border-red-200 bg-red-50">
          <Card.Content className="p-6 text-center text-red-600">
            Erro ao carregar dados: {error}
          </Card.Content>
        </Card>
      </div>
    );
  }

  if (!data) return null;

  const result = data.latest_result;

  return (
    <div className="max-w-4xl mx-auto p-6 space-y-6">
      <h1 className="text-3xl font-bold text-gray-800">
        {gameLabels[gameType]}
      </h1>

      {data.is_loading && (
        <Card className="border-amber-200 bg-amber-50">
          <Card.Content className="p-4 flex items-center gap-3">
            <Spinner size="sm" />
            <span className="text-amber-700">Carregando resultados históricos...</span>
          </Card.Content>
        </Card>
      )}

      {result && (
        <Card className="overflow-hidden">
          <Card.Header className="p-6 pb-2">
            <div className="flex items-center justify-between w-full">
              <div>
                <Card.Title className="text-xl">Concurso {result.contest_id}</Card.Title>
                <Card.Description>{result.draw_date}</Card.Description>
              </div>
              {result.accumulated && (
                <Chip color="warning" variant="primary" size="sm">
                  Acumulou!
                </Chip>
              )}
            </div>
          </Card.Header>
          <Card.Content className="p-6 pt-2">
            <div className="flex flex-wrap gap-3 mb-6 justify-center">
              {result.numbers.map((num, i) => (
                <LotteryBall key={i} number={num} size="lg" />
              ))}
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div className="bg-gray-50 rounded-xl p-4 text-center">
                <p className="text-sm text-gray-500 mb-1">{prizeLabels[gameType]}</p>
                <p className="text-xl font-bold text-gray-800">
                  {result.prize_6_hits || 'Acumulou'}
                </p>
              </div>
              <div className="bg-gray-50 rounded-xl p-4 text-center">
                <p className="text-sm text-gray-500 mb-1">Ganhadores</p>
                <p className="text-xl font-bold text-gray-800">
                  {result.winners_6_hits > 0 ? result.winners_6_hits : 'Nenhum'}
                </p>
              </div>
            </div>
          </Card.Content>
        </Card>
      )}

      <div className="grid grid-cols-1 sm:grid-cols-2 gap-6">
        <Card>
          <Card.Content className="p-6 text-center">
            <p className="text-sm text-gray-500 mb-2">Próximo Sorteio</p>
            <p className="text-2xl font-bold text-gray-800">{data.next_draw_date}</p>
          </Card.Content>
        </Card>
        <Card>
          <Card.Content className="p-6 text-center">
            <p className="text-sm text-gray-500 mb-2">Dias até o Sorteio</p>
            <p className="text-4xl font-bold text-emerald-600">
              {data.days_until_draw === 0 ? 'Hoje!' : data.days_until_draw}
            </p>
          </Card.Content>
        </Card>
      </div>

      {result?.next_prize_estimate && (
        <Card className="bg-gradient-to-r from-emerald-500 to-emerald-600 text-white">
          <Card.Content className="p-6 text-center">
            <p className="text-sm text-white/80 mb-1">Prêmio Estimado (Próximo Concurso)</p>
            <p className="text-3xl font-bold">{result.next_prize_estimate}</p>
          </Card.Content>
        </Card>
      )}
    </div>
  );
}
