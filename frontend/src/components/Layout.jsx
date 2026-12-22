import React, { useEffect, useState } from 'react';
import { NavLink, useLocation, useNavigate } from 'react-router-dom';
import {
  LayoutDashboard,
  Building2,
  Map,
  KanbanSquare,
  PlusSquare,
  CheckSquare,
  LogOut,
  Menu,
  X,
  Armchair,
} from 'lucide-react';
import { useAuth } from '../context/AuthContext.jsx';
import StatusBadge from './StatusBadge.jsx';

export default function Layout({ children }) {
  const [sidebarOpen, setSidebarOpen] = useState(false);
  const { user, isAdmin, logout } = useAuth();
  const location = useLocation();
  const navigate = useNavigate();

  useEffect(() => {
    setSidebarOpen(false);
  }, [location.pathname]);

  const navItems = [
    { to: '/', label: 'Dashboard', icon: LayoutDashboard, end: true },
    { to: '/rooms', label: 'Room Management', icon: Building2 },
    { to: '/floor-plan', label: 'Floor Plan', icon: Map },
    { to: '/kanban', label: 'Kanban Board', icon: KanbanSquare },
    { to: '/tasks/new', label: isAdmin ? 'Create / Edit Task' : 'Task Editor (Admin)', icon: PlusSquare },
    { to: '/my-tasks', label: 'My Assigned Tasks', icon: CheckSquare },
  ];

  function handleLogout() {
    logout();
    navigate('/login');
  }

  return (
    <div className="app-shell">
      <div
        className={`mobile-overlay ${sidebarOpen ? 'open' : ''}`}
        onClick={() => setSidebarOpen(false)}
        aria-hidden="true"
      />

      <aside className={`sidebar ${sidebarOpen ? 'open' : ''}`} aria-label="Main navigation">
        <div className="sidebar-brand">
          <div className="brand-icon" aria-hidden="true">
            <Armchair size={20} />
          </div>
          <div>
            <div className="brand-title">RustRooms</div>
            <div className="brand-subtitle">Rooms, Tasks &amp; Floor Plan</div>
          </div>
        </div>

        <nav className="sidebar-nav">
          {navItems.map(({ to, label, icon: Icon, end }) => (
            <NavLink
              key={to}
              to={to}
              end={end}
              className={({ isActive }) => `nav-link ${isActive ? 'active' : ''}`}
            >
              <Icon size={18} aria-hidden="true" />
              <span>{label}</span>
            </NavLink>
          ))}
        </nav>

        {user && (
          <div className="sidebar-footer">
            <div style={{ marginBottom: 8 }}>
              <div style={{ color: '#f8fafc', fontWeight: 600, fontSize: '0.88rem' }}>{user.display_name}</div>
              <div style={{ marginTop: 4, display: 'flex', alignItems: 'center', gap: 6, flexWrap: 'wrap' }}>
                <StatusBadge status={user.role} />
              </div>
              {user.assigned_seat_label && (
                <div style={{ marginTop: 6, fontSize: '0.75rem', color: '#94a3b8' }}>
                  {user.assigned_table_name} · {user.assigned_seat_label}
                </div>
              )}
            </div>
            <button type="button" className="sidebar-logout-btn" onClick={handleLogout}>
              <LogOut size={15} />
              Sign Out
            </button>
          </div>
        )}
      </aside>

      <div className="main-area">
        <header className="topbar">
          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            <div className="brand-icon" style={{ width: 30, height: 30 }} aria-hidden="true">
              <Armchair size={16} />
            </div>
            <strong style={{ fontSize: '0.96rem' }}>RustRooms</strong>
          </div>
          <button
            type="button"
            className="icon-btn"
            aria-label={sidebarOpen ? 'Close menu' : 'Open menu'}
            onClick={() => setSidebarOpen((open) => !open)}
          >
            {sidebarOpen ? <X size={20} /> : <Menu size={20} />}
          </button>
        </header>

        <main className="page-content">{children}</main>
      </div>
    </div>
  );
}
