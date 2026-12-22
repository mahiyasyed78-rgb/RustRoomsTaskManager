import React, { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { Loader2, RefreshCw, PlusSquare, Edit3, Trash2 } from 'lucide-react';
import { api } from '../api/client.js';
import { useAuth } from '../context/AuthContext.jsx';
import StatusBadge from '../components/StatusBadge.jsx';
import FeedbackBanner from '../components/FeedbackBanner.jsx';

const COLUMNS = [
  { key: 'todo', title: 'To do' },
  { key: 'in_progress', title: 'In progress' },
  { key: 'done', title: 'Done' },
];

export default function KanbanPage() {
  const { isAdmin } = useAuth();
  const [rooms, setRooms] = useState([]);
  const [tasks, setTasks] = useState([]);
  const [roomFilter, setRoomFilter] = useState('');
  const [loading, setLoading] = useState(true);
  const [feedback, setFeedback] = useState(null);

  async function loadData(selectedRoomId = roomFilter) {
    setLoading(true);
    try {
      const [roomsRes, tasksRes] = await Promise.all([
        api.getRooms(),
        api.getTasks(selectedRoomId || undefined),
      ]);
      setRooms(roomsRes);
      setTasks(tasksRes);
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message || 'Could not load Kanban tasks.' });
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    loadData('');
  }, []);

  async function handleStatusChange(taskId, nextStatus) {
    setFeedback(null);
    try {
      await api.updateTaskStatus(taskId, nextStatus);
      await loadData(roomFilter);
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message });
    }
  }

  async function handleToggleSubtask(subtaskId, currentCompleted) {
    setFeedback(null);
    try {
      const updated = await api.updateSubtask(subtaskId, { is_completed: !currentCompleted });
      if (updated.status === 'done' && updated.subtask_total > 0 && updated.subtask_completed === updated.subtask_total) {
        setFeedback({
          variant: 'success',
          text: `All subtasks completed! "${updated.title}" was automatically moved to Done.`,
        });
      }
      await loadData(roomFilter);
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message });
    }
  }

  async function handleDeleteTask(task) {
    if (!window.confirm(`Delete task "${task.title}"?`)) {
      return;
    }
    setFeedback(null);
    try {
      await api.deleteTask(task.id);
      setFeedback({ variant: 'success', text: `Task "${task.title}" deleted.` });
      await loadData(roomFilter);
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message || 'Could not delete task.' });
    }
  }

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Kanban Board</h1>
          <p className="page-subtitle">
            Manage task progress across To do, In progress, and Done. Shares live SQLite records with the floor plan.
          </p>
        </div>
        <div className="btn-row">
          <select
            aria-label="Filter by room"
            className="select"
            style={{ width: 'auto', minWidth: 180 }}
            value={roomFilter}
            onChange={(e) => {
              setRoomFilter(e.target.value);
              loadData(e.target.value);
            }}
          >
            <option value="">All Rooms</option>
            {rooms.map((r) => (
              <option key={r.id} value={String(r.id)}>
                {r.name}
              </option>
            ))}
          </select>
          <button type="button" className="btn btn-secondary btn-sm" onClick={() => loadData(roomFilter)}>
            <RefreshCw size={15} /> Refresh
          </button>
          {isAdmin && (
            <Link to="/tasks/new" className="btn btn-primary btn-sm">
              <PlusSquare size={15} /> New Task
            </Link>
          )}
        </div>
      </div>

      {feedback && <FeedbackBanner variant={feedback.variant}>{feedback.text}</FeedbackBanner>}

      {loading ? (
        <div className="loading-state">
          <Loader2 size={20} className="spinner" />
          <span>Loading Kanban board...</span>
        </div>
      ) : (
        <div className="kanban-grid">
          {COLUMNS.map((col) => {
            const colTasks = tasks.filter((t) => t.status === col.key);
            return (
              <section key={col.key} className="kanban-column" aria-label={col.title}>
                <div className="kanban-col-header">
                  <span className="kanban-col-title">{col.title}</span>
                  <span className="badge badge-neutral">{colTasks.length}</span>
                </div>

                {colTasks.length === 0 ? (
                  <p style={{ fontSize: '0.82rem', color: 'var(--text-muted)', textAlign: 'center', margin: '24px 0' }}>
                    No tasks in {col.title}.
                  </p>
                ) : (
                  <div className="kanban-cards">
                    {colTasks.map((task) => {
                      const pct =
                        task.subtask_total > 0
                          ? Math.round((task.subtask_completed / task.subtask_total) * 100)
                          : 0;
                      const assignmentLabel =
                        task.assignment_type === 'group'
                          ? `Group · ${task.table_name}`
                          : `Seat · ${task.seat_label} (${task.seat_table_name})`;

                      return (
                        <article key={task.id} className="task-card">
                          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', gap: 8 }}>
                            <h3 className="task-card-title">{task.title}</h3>
                            {isAdmin && (
                              <div className="btn-row" style={{ gap: 4 }}>
                                <Link
                                  to={`/tasks/${task.id}/edit`}
                                  className="icon-btn"
                                  title="Edit task"
                                  aria-label={`Edit ${task.title}`}
                                >
                                  <Edit3 size={13} />
                                </Link>
                                <button
                                  type="button"
                                  className="icon-btn"
                                  title="Delete task"
                                  aria-label={`Delete ${task.title}`}
                                  onClick={() => handleDeleteTask(task)}
                                >
                                  <Trash2 size={13} color="#b91c1c" />
                                </button>
                              </div>
                            )}
                          </div>

                          <p className="task-card-desc">{task.description || 'No description.'}</p>

                          <div className="task-meta-row">
                            <span className="badge badge-neutral">{task.room_name}</span>
                            <StatusBadge status={task.assignment_type} label={assignmentLabel} />
                          </div>

                          {task.subtask_total > 0 && (
                            <>
                              <div className="progress-bar-wrap">
                                <div className="progress-label">
                                  <span>Subtask Progress</span>
                                  <span>
                                    {task.subtask_completed}/{task.subtask_total} ({pct}%)
                                  </span>
                                </div>
                                <div className="progress-track">
                                  <div className="progress-fill" style={{ width: `${pct}%` }} />
                                </div>
                              </div>

                              <div className="subtask-list">
                                {task.subtasks.map((sub) => (
                                  <label key={sub.id} className={`subtask-item ${task.can_edit ? '' : 'disabled'}`}>
                                    <input
                                      type="checkbox"
                                      checked={sub.is_completed === 1}
                                      disabled={!task.can_edit}
                                      onChange={() => handleToggleSubtask(sub.id, sub.is_completed === 1)}
                                    />
                                    <span className={sub.is_completed === 1 ? 'subtask-done' : ''}>{sub.title}</span>
                                  </label>
                                ))}
                              </div>
                            </>
                          )}

                          {task.can_edit ? (
                            <div className="btn-row" role="group" aria-label={`Change status for ${task.title}`}>
                              {COLUMNS.map((target) => (
                                <button
                                  key={target.key}
                                  type="button"
                                  className={`btn btn-xs ${task.status === target.key ? 'btn-primary' : 'btn-secondary'}`}
                                  onClick={() => handleStatusChange(task.id, target.key)}
                                  aria-pressed={task.status === target.key}
                                >
                                  {target.title}
                                </button>
                              ))}
                            </div>
                          ) : (
                            <span className="badge badge-neutral">Read-only</span>
                          )}
                        </article>
                      );
                    })}
                  </div>
                )}
              </section>
            );
          })}
        </div>
      )}
    </div>
  );
}
