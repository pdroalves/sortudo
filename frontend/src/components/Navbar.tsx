import { Link, useLocation, useParams } from 'react-router-dom';
import type { GameType } from '../types';

const navItems = [
  { path: '', label: 'Painel' },
  { path: '/history', label: 'Histórico' },
  { path: '/stats', label: 'Estatísticas' },
  { path: '/ticket', label: 'Conferir Bilhete' },
];

const gameLabels: Record<GameType, string> = {
  megasena: 'Mega-Sena',
  lotofacil: 'LotoFácil',
};

const gameColors: Record<GameType, string> = {
  megasena: 'from-emerald-600 to-emerald-800',
  lotofacil: 'from-purple-600 to-purple-800',
};

export default function Navbar() {
  const location = useLocation();
  const { game } = useParams<{ game: string }>();
  const gameType = (game as GameType) || 'megasena';

  return (
    <nav className={`bg-gradient-to-r ${gameColors[gameType] || gameColors.megasena} shadow-lg`}>
      <div className="max-w-7xl mx-auto px-4">
        <div className="flex items-center justify-between h-16">
          <Link to="/" className="flex items-center gap-2 text-white font-bold text-xl hover:opacity-80 transition-opacity">
            <span className="text-2xl">🍀</span>
            <span>Sortudo</span>
            {game && (
              <span className="ml-2 text-sm font-normal bg-white/20 px-2 py-0.5 rounded-full">
                {gameLabels[gameType]}
              </span>
            )}
          </Link>

          {game && (
            <div className="flex items-center gap-1">
              {navItems.map((item) => {
                const fullPath = `/${game}${item.path}`;
                const isActive = location.pathname === fullPath;
                return (
                  <Link
                    key={item.path}
                    to={fullPath}
                    className={`px-3 py-2 rounded-lg text-sm font-medium transition-all ${
                      isActive
                        ? 'bg-white/25 text-white'
                        : 'text-white/70 hover:text-white hover:bg-white/10'
                    }`}
                  >
                    {item.label}
                  </Link>
                );
              })}
            </div>
          )}
        </div>
      </div>
    </nav>
  );
}
