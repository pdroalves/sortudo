import { Link } from 'react-router-dom';
import { Card } from '@heroui/react';

const games = [
  {
    id: 'megasena',
    name: 'Mega-Sena',
    description: '6 números de 1 a 60',
    schedule: 'Sorteios: Quarta e Sábado',
    gradient: 'from-emerald-500 to-emerald-700',
    emoji: '💰',
  },
  {
    id: 'lotofacil',
    name: 'LotoFácil',
    description: '15 números de 1 a 25',
    schedule: 'Sorteios: Segunda, Quarta e Sexta',
    gradient: 'from-purple-500 to-purple-700',
    emoji: '🎯',
  },
];

export default function GameSelection() {
  return (
    <div className="min-h-screen bg-gradient-to-br from-gray-50 to-gray-100 flex flex-col items-center justify-center p-4">
      <div className="text-center mb-12">
        <h1 className="text-5xl font-bold text-gray-800 mb-2">
          <span className="text-4xl mr-2">🍀</span> Sortudo
        </h1>
        <p className="text-gray-500 text-lg">Acompanhe os resultados das loterias brasileiras</p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-8 max-w-2xl w-full">
        {games.map((game) => (
          <Link key={game.id} to={`/${game.id}`} className="block group">
            <Card className="overflow-hidden transition-all duration-300 group-hover:shadow-xl group-hover:scale-[1.02]">
              <div className={`bg-gradient-to-br ${game.gradient} p-8 text-white text-center`}>
                <span className="text-5xl mb-4 block">{game.emoji}</span>
                <h2 className="text-2xl font-bold mb-2">{game.name}</h2>
                <p className="text-white/80">{game.description}</p>
                <p className="text-white/60 text-sm mt-2">{game.schedule}</p>
              </div>
              <Card.Content className="p-4 text-center">
                <span className="text-sm text-gray-500 group-hover:text-gray-700 transition-colors">
                  Clique para acessar →
                </span>
              </Card.Content>
            </Card>
          </Link>
        ))}
      </div>
    </div>
  );
}
