import { useEffect, useState } from 'react';
import { useParams } from 'react-router-dom';
import { Card, Spinner } from '@heroui/react';
import { fetchStats } from '../api';
import type { ApiStatsResponse, GameType } from '../types';

export default function Statistics() {
  const { game } = useParams<{ game: string }>();
  const gameType = (game || 'megasena') as GameType;
  const [data, setData] = useState<ApiStatsResponse | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setLoading(true);
    fetchStats(gameType)
      .then(setData)
      .catch(() => setData(null))
      .finally(() => setLoading(false));
  }, [gameType]);

  if (loading) {
    return (
      <div className="flex items-center justify-center min-h-[60vh]">
        <Spinner size="lg" />
      </div>
    );
  }

  if (!data) {
    return (
      <div className="max-w-5xl mx-auto p-6">
        <Card>
          <Card.Content className="p-8 text-center text-gray-500">
            Erro ao carregar estatísticas.
          </Card.Content>
        </Card>
      </div>
    );
  }

  const summary = data.summary;
  const highThreshold = Math.ceil(data.max_number / 2);

  return (
    <div className="max-w-5xl mx-auto p-6 space-y-6">
      <h1 className="text-3xl font-bold text-gray-800">Estatísticas</h1>

      {summary && (
        <>
          <p className="text-sm text-gray-500">
            Baseado em {summary.total_contests} concursos
          </p>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
            <Card>
              <Card.Header className="p-4 pb-2">
                <Card.Title>Números Mais Frequentes</Card.Title>
              </Card.Header>
              <Card.Content className="p-4 pt-0">
                <div className="space-y-2">
                  {summary.most_frequent.map((n) => (
                    <div key={n.number} className="flex items-center gap-3">
                      <span className="w-8 h-8 rounded-full bg-emerald-100 text-emerald-700 font-bold text-sm flex items-center justify-center">
                        {String(n.number).padStart(2, '0')}
                      </span>
                      <div className="flex-1">
                        <div className="h-3 bg-gray-100 rounded-full overflow-hidden">
                          <div
                            className="h-full bg-emerald-500 rounded-full transition-all"
                            style={{ width: `${n.percentage}%` }}
                          />
                        </div>
                      </div>
                      <span className="text-sm text-gray-600 tabular-nums min-w-[80px] text-right">
                        {n.count}x ({n.percentage.toFixed(1)}%)
                      </span>
                    </div>
                  ))}
                </div>
              </Card.Content>
            </Card>

            <Card>
              <Card.Header className="p-4 pb-2">
                <Card.Title>Números Menos Frequentes</Card.Title>
              </Card.Header>
              <Card.Content className="p-4 pt-0">
                <div className="space-y-2">
                  {summary.least_frequent.map((n) => (
                    <div key={n.number} className="flex items-center gap-3">
                      <span className="w-8 h-8 rounded-full bg-red-100 text-red-700 font-bold text-sm flex items-center justify-center">
                        {String(n.number).padStart(2, '0')}
                      </span>
                      <div className="flex-1">
                        <div className="h-3 bg-gray-100 rounded-full overflow-hidden">
                          <div
                            className="h-full bg-red-400 rounded-full transition-all"
                            style={{ width: `${n.percentage}%` }}
                          />
                        </div>
                      </div>
                      <span className="text-sm text-gray-600 tabular-nums min-w-[80px] text-right">
                        {n.count}x ({n.percentage.toFixed(1)}%)
                      </span>
                    </div>
                  ))}
                </div>
              </Card.Content>
            </Card>

            <Card>
              <Card.Header className="p-4 pb-2">
                <Card.Title>Números Mais Atrasados</Card.Title>
              </Card.Header>
              <Card.Content className="p-4 pt-0">
                <div className="space-y-2">
                  {summary.coldest_numbers.map((n) => (
                    <div key={n.number} className="flex items-center justify-between">
                      <span className="w-8 h-8 rounded-full bg-blue-100 text-blue-700 font-bold text-sm flex items-center justify-center">
                        {String(n.number).padStart(2, '0')}
                      </span>
                      <span className="text-sm text-gray-600">
                        {n.contests_since_last} concursos sem sair
                      </span>
                    </div>
                  ))}
                </div>
              </Card.Content>
            </Card>

            <Card>
              <Card.Header className="p-4 pb-2">
                <Card.Title>Distribuição Par/Ímpar</Card.Title>
              </Card.Header>
              <Card.Content className="p-4 pt-0 space-y-4">
                <div>
                  <div className="flex justify-between text-sm text-gray-600 mb-1">
                    <span>Pares</span>
                    <span>{summary.even_odd_ratio[0].toFixed(1)}%</span>
                  </div>
                  <div className="h-4 bg-gray-100 rounded-full overflow-hidden">
                    <div
                      className="h-full bg-blue-500 rounded-full"
                      style={{ width: `${summary.even_odd_ratio[0]}%` }}
                    />
                  </div>
                </div>
                <div>
                  <div className="flex justify-between text-sm text-gray-600 mb-1">
                    <span>Ímpares</span>
                    <span>{summary.even_odd_ratio[1].toFixed(1)}%</span>
                  </div>
                  <div className="h-4 bg-gray-100 rounded-full overflow-hidden">
                    <div
                      className="h-full bg-purple-500 rounded-full"
                      style={{ width: `${summary.even_odd_ratio[1]}%` }}
                    />
                  </div>
                </div>
                <div className="border-t pt-4 mt-4">
                  <div className="flex justify-between text-sm text-gray-600 mb-1">
                    <span>Baixos (1-{highThreshold})</span>
                    <span>{summary.high_low_ratio[1].toFixed(1)}%</span>
                  </div>
                  <div className="h-4 bg-gray-100 rounded-full overflow-hidden">
                    <div
                      className="h-full bg-amber-500 rounded-full"
                      style={{ width: `${summary.high_low_ratio[1]}%` }}
                    />
                  </div>
                </div>
                <div>
                  <div className="flex justify-between text-sm text-gray-600 mb-1">
                    <span>Altos ({highThreshold + 1}-{data.max_number})</span>
                    <span>{summary.high_low_ratio[0].toFixed(1)}%</span>
                  </div>
                  <div className="h-4 bg-gray-100 rounded-full overflow-hidden">
                    <div
                      className="h-full bg-orange-500 rounded-full"
                      style={{ width: `${summary.high_low_ratio[0]}%` }}
                    />
                  </div>
                </div>
              </Card.Content>
            </Card>
          </div>
        </>
      )}

      {data.heatmap.length > 0 && (
        <Card>
          <Card.Header className="p-4 pb-2">
            <Card.Title>Mapa de Calor</Card.Title>
            <Card.Description>Intensidade baseada na frequência de aparição</Card.Description>
          </Card.Header>
          <Card.Content className="p-4 pt-0">
            <div className="flex flex-wrap gap-2 justify-center">
              {data.heatmap.map((item) => (
                <div
                  key={item.number}
                  className="w-12 h-12 rounded-lg flex flex-col items-center justify-center text-white font-bold text-sm cursor-default transition-transform hover:scale-110"
                  style={{
                    backgroundColor: `rgba(16, 185, 129, ${item.intensity})`,
                  }}
                  title={`${item.number}: ${item.count} vezes (${item.intensity_pct}%)`}
                >
                  <span>{item.number}</span>
                  <span className="text-[10px] font-normal opacity-80">{item.count}</span>
                </div>
              ))}
            </div>
          </Card.Content>
        </Card>
      )}

      {data.top_pairs.length > 0 && (
        <Card>
          <Card.Header className="p-4 pb-2">
            <Card.Title>Pares Mais Frequentes</Card.Title>
            <Card.Description>Números que mais saem juntos</Card.Description>
          </Card.Header>
          <Card.Content className="p-4 pt-0">
            <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 gap-3">
              {data.top_pairs.map((pair, i) => (
                <div
                  key={i}
                  className="flex items-center justify-between bg-gray-50 rounded-lg p-3"
                >
                  <div className="flex gap-1">
                    <span className="w-8 h-8 rounded-full bg-emerald-100 text-emerald-700 font-bold text-xs flex items-center justify-center">
                      {pair.num1}
                    </span>
                    <span className="w-8 h-8 rounded-full bg-emerald-100 text-emerald-700 font-bold text-xs flex items-center justify-center">
                      {pair.num2}
                    </span>
                  </div>
                  <span className="text-sm text-gray-500">{pair.count}x</span>
                </div>
              ))}
            </div>
          </Card.Content>
        </Card>
      )}
    </div>
  );
}
