import { BrowserRouter, Routes, Route, Outlet } from 'react-router-dom';
import Navbar from './components/Navbar';
import GameSelection from './pages/GameSelection';
import Dashboard from './pages/Dashboard';
import History from './pages/History';
import Statistics from './pages/Statistics';
import TicketChecker from './pages/TicketChecker';

function GameLayout() {
  return (
    <>
      <Navbar />
      <main className="flex-1 bg-gray-50">
        <Outlet />
      </main>
    </>
  );
}

export default function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route path="/" element={<GameSelection />} />
        <Route path="/:game" element={<GameLayout />}>
          <Route index element={<Dashboard />} />
          <Route path="history" element={<History />} />
          <Route path="stats" element={<Statistics />} />
          <Route path="ticket" element={<TicketChecker />} />
        </Route>
      </Routes>
    </BrowserRouter>
  );
}
