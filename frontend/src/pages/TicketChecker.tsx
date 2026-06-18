import { useEffect, useState } from 'react';
import { useParams } from 'react-router-dom';
import { Card, Button, Input, Spinner } from '@heroui/react';
import { fetchGameInfo, checkTicket } from '../api';
import type { ApiGameInfo, ApiTicketResult, GameType } from '../types';
import LotteryBall from '../components/LotteryBall';

export default function TicketChecker() {
  const { game } = useParams<{ game: string }>();
  const gameType = (game || 'megasena') as GameType;

  const [gameInfo, setGameInfo] = useState<ApiGameInfo | null>(null);
  const [selectedNumbers, setSelectedNumbers] = useState<Set<number>>(new Set());
  const [contestId, setContestId] = useState('');
  const [result, setResult] = useState<ApiTicketResult | null>(null);
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setSelectedNumbers(new Set());
    setContestId('');
    setResult(null);
    setError(null);
    fetchGameInfo(gameType).then(setGameInfo);
  }, [gameType]);

  if (!gameInfo) {
    return (
      <div className="flex items-center justify-center min-h-[60vh]">
        <Spinner size="lg" />
      </div>
    );
  }

  function toggleNumber(n: number) {
    setSelectedNumbers((prev) => {
      const next = new Set(prev);
      if (next.has(n)) {
        next.delete(n);
      } else if (next.size < gameInfo!.max_ticket_numbers) {
        next.add(n);
      }
      return next;
    });
  }

  async function handleCheck() {
    if (!contestId.trim()) {
      setError('Informe o número do concurso');
      return;
    }
    if (selectedNumbers.size < gameInfo!.min_ticket_numbers) {
      setError(`Selecione pelo menos ${gameInfo!.min_ticket_numbers} números`);
      return;
    }
    setError(null);
    setChecking(true);
    try {
      const res = await checkTicket(
        gameType,
        parseInt(contestId),
        Array.from(selectedNumbers).sort((a, b) => a - b),
      );
      setResult(res);
      if (res.error) setError(res.error);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Erro desconhecido');
    } finally {
      setChecking(false);
    }
  }

  function handleClear() {
    setSelectedNumbers(new Set());
    setContestId('');
    setResult(null);
    setError(null);
  }

  const numbers = Array.from({ length: gameInfo.max_number }, (_, i) => i + 1);
  const gridCols = gameType === 'lotofacil' ? 'grid-cols-5' : 'grid-cols-10';

  return (
    <div className="max-w-4xl mx-auto p-6 space-y-6">
      <h1 className="text-3xl font-bold text-gray-800">Conferir Bilhete</h1>

      <Card>
        <Card.Header className="p-4 pb-2">
          <Card.Title>Selecione seus números</Card.Title>
          <Card.Description>
            Escolha de {gameInfo.min_ticket_numbers} a {gameInfo.max_ticket_numbers} números
            ({selectedNumbers.size} selecionado{selectedNumbers.size !== 1 ? 's' : ''})
          </Card.Description>
        </Card.Header>
        <Card.Content className="p-4 pt-0">
          <div className={`grid ${gridCols} gap-2 mb-4`}>
            {numbers.map((n) => {
              const selected = selectedNumbers.has(n);
              return (
                <button
                  key={n}
                  type="button"
                  onClick={() => toggleNumber(n)}
                  className={`w-full aspect-square rounded-full font-bold text-sm transition-all ${
                    selected
                      ? 'bg-emerald-500 text-white shadow-md scale-110'
                      : 'bg-gray-100 text-gray-600 hover:bg-gray-200'
                  }`}
                >
                  {String(n).padStart(2, '0')}
                </button>
              );
            })}
          </div>

          <div className="flex gap-3 items-end">
            <div className="flex-1">
              <Input
                type="number"
                placeholder="Número do concurso"
                value={contestId}
                onChange={(e) => setContestId(e.target.value)}
              />
            </div>
            <Button
              variant="primary"
              onPress={handleCheck}
              isDisabled={checking || selectedNumbers.size < gameInfo.min_ticket_numbers}
            >
              {checking ? <Spinner size="sm" /> : 'Conferir'}
            </Button>
            <Button variant="outline" onPress={handleClear}>
              Limpar
            </Button>
          </div>
        </Card.Content>
      </Card>

      {error && (
        <Card className="border-red-200 bg-red-50">
          <Card.Content className="p-4 text-red-600">{error}</Card.Content>
        </Card>
      )}

      {result?.message && !result.error && (
        <Card className="border-amber-200 bg-amber-50">
          <Card.Content className="p-4 text-amber-700">{result.message}</Card.Content>
        </Card>
      )}

      {result?.result && (
        <Card className="overflow-hidden">
          <Card.Header className="p-4 pb-2">
            <Card.Title>
              Resultado - Concurso {result.result.contest_id}
            </Card.Title>
            <Card.Description>{result.result.draw_date}</Card.Description>
          </Card.Header>
          <Card.Content className="p-4 pt-2 space-y-6">
            <div>
              <p className="text-sm text-gray-500 mb-2">Números sorteados</p>
              <div className="flex flex-wrap gap-2">
                {result.result.winning_numbers.map((n, i) => (
                  <LotteryBall
                    key={i}
                    number={n.number}
                    size="md"
                    variant={n.matched ? 'matched' : 'default'}
                  />
                ))}
              </div>
            </div>
            <div>
              <p className="text-sm text-gray-500 mb-2">Seus números</p>
              <div className="flex flex-wrap gap-2">
                {result.result.ticket_numbers.map((n, i) => (
                  <LotteryBall
                    key={i}
                    number={n.number}
                    size="md"
                    variant={n.matched ? 'matched' : 'missed'}
                  />
                ))}
              </div>
            </div>
            <div
              className={`text-center p-4 rounded-xl ${
                result.result.match_count >= gameInfo.numbers_per_draw
                  ? 'bg-green-50 text-green-700'
                  : 'bg-gray-50 text-gray-700'
              }`}
            >
              <p className="text-lg font-bold">
                {result.result.match_count} acerto{result.result.match_count !== 1 ? 's' : ''}
              </p>
            </div>
          </Card.Content>
        </Card>
      )}
    </div>
  );
}
