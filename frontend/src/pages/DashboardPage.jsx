import React, { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import {
  Building2,
  Armchair,
  KanbanSquare,
  CheckCircle2,
  Clock,
  ListTodo,
  Loader2,
  Map,
  PlusSquare,
  CheckSquare,
} from 'lucide-react';
import { api } from '../api/client.js';
import { useAuth } from '../context/AuthContext.jsx';
import StatusBadge from '../components/StatusBadge.jsx';
import FeedbackBanner from '../components/FeedbackBanner.jsx';

export default function DashboardPage() {
  const { user, isAdmin } = useAuth();
  const [rooms, setRooms] = useState([]);
  const [tasks, setTasks] = useState([]);
  const [myTasks, setMyTasks] = useState([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');

  useEffect(() => {
    let active = true;
    async function load() {
      setLoading(true);
      setError('');
      try {
        const [roomsRes, tasksRes, myTasksRes] = await Promise.all([
          api.getRooms(),
          api.getTasks(),
          api.getMyTasks(),
        ]);
        if (active) {
          setRooms(roomsRes);
          setTasks(tasksRes);
          setMyTasks(myTasksRes);
        }
      } catch (err) {
        if (active) setError(err.message || 'Could not load dashboard data.');
      } finally {
        if (active) setLoading(false);
      }
    }
    load();
    return () => {
      active = false;
    };
  }, []);

  if (loading) {
    return (
      <div className="loading-state">
        <Loader2 size={20} className="spinner" />
        <span>Loading dashboard...</span>
      </div>
    );
  }

  const totalTables = rooms.reduce((sum, r) => sum + r.table_count, 0);
  const totalSeats = rooms.reduce((sum, r) => sum + r.seat_count, 0);
  const todoCount = tasks.filter((t) => t.status === 'todo').length;
  const inProgressCount = tasks.filter((t) => t.status === 'in_progress').length;
  const doneCount = tasks.filter((t) => t.status === 'done').length;

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Welcome, {user?.display_name}</h1>
          <p className="page-subtitle">
            {isAdmin
              ? 'Admin access: manage rooms, tables, seats, tasks, subtasks, and assignments.'
              : `Regular user access: assigned to ${user?.assigned_table_name || 'no table'} · ${user?.assigned_seat_label || 'no seat'}.`}
          </p>
        </div>
        <div className="btn-row">
          <Link to="/floor-plan" className="btn btn-secondary">
            <Map size={16} /> Open Floor Plan
          </Link>
          <Link to="/kanban" className="btn btn-primary">
            <KanbanSquare size={16} /> Open Kanban
          </Link>
        </div>
      </div>

      {error && <FeedbackBanner variant="danger">{error}</FeedbackBanner>}

      <div className="stats-grid">
        <div className="stat-card">
          <div className="stat-top"><span>Rooms</span><Building2 size={17} /></div>
          <div className="stat-value">{rooms.length}</div>
          <div className="stat-meta">{totalTables} tables · {totalSeats} seats</div>
        </div>
        <div className="stat-card">
          <div className="stat-top"><span>To do</span><ListTodo size={17} /></div>
          <div className="stat-value">{todoCount}</div>
          <div className="stat-meta">Pending tasks</div>
        </div>
        <div className="stat-card">
          <div className="stat-top"><span>In progress</span><Clock size={17} /></div>
          <div className="stat-value">{inProgressCount}</div>
          <div className="stat-meta">Active tasks</div>
        </div>
        <div className="stat-card">
          <div className="stat-top"><span>Done</span><CheckCircle2 size={17} /></div>
          <div className="stat-value">{doneCount}</div>
          <div className="stat-meta">Completed tasks</div>
        </div>
        <div className="stat-card">
          <div className="stat-top"><span>My Authorized Tasks</span><CheckSquare size={17} /></div>
          <div className="stat-value">{myTasks.length}</div>
          <div className="stat-meta">{isAdmin ? 'All workspace tasks' : 'Seat & table tasks'}</div>
        </div>
      </div>

      <div className="two-col-grid">
        <div className="card">
          <div className="card-header">
            <h2 className="card-title">Rooms Overview</h2>
            <Link to="/rooms" className="btn btn-secondary btn-sm">Manage Rooms</Link>
          </div>
          {rooms.length === 0 ? (
            <div className="empty-state">
              <Building2 size={28} />
              <div className="empty-state-title">No rooms yet</div>
            </div>
          ) : (
            <div className="form-stack" style={{ gap: 10 }}>
              {rooms.map((room) => (
                <div key={room.id} className="room-detail-box" style={{ marginBottom: 0 }}>
                  <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 10 }}>
                    <strong>{room.name}</strong>
                    <span className="badge badge-primary">{room.task_count} tasks</span>
                  </div>
                  <p style={{ margin: '4px 0 8px', fontSize: '0.84rem', color: 'var(--text-secondary)' }}>
                    {room.description || 'No description provided.'}
                  </p>
                  <div style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>
                    {room.table_count} tables · {room.seat_count} seats
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>

        <div className="card">
          <div className="card-header">
            <h2 className="card-title">Quick Actions</h2>
            <StatusBadge status={user?.role} />
          </div>
          <div className="form-stack" style={{ gap: 10 }}>
            <Link to="/floor-plan" className="btn btn-secondary" style={{ justifyContent: 'flex-start' }}>
              <Map size={16} /> View interactive room floor plan
            </Link>
            <Link to="/kanban" className="btn btn-secondary" style={{ justifyContent: 'flex-start' }}>
              <KanbanSquare size={16} /> Update task statuses on Kanban board
            </Link>
            <Link to="/my-tasks" className="btn btn-secondary" style={{ justifyContent: 'flex-start' }}>
              <CheckSquare size={16} /> View my seat &amp; table assigned tasks
            </Link>
            {isAdmin && (
              <Link to="/tasks/new" className="btn btn-primary" style={{ justifyContent: 'flex-start' }}>
                <PlusSquare size={16} /> Create a new group or individual task
              </Link>
            )}
            <div style={{ padding: '12px', background: 'var(--surface-muted)', borderRadius: 8, fontSize: '0.82rem', color: 'var(--text-secondary)', marginTop: 4 }}>
              <strong style={{ display: 'flex', alignItems: 'center', gap: 6, marginBottom: 4 }}>
                <Armchair size={14} /> Permission Enforcement
              </strong>
              All role and task ownership checks are enforced strictly in the Rust Axum backend, not just in React.
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
