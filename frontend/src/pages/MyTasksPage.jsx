import React, { useEffect, useState } from 'react';
import { CheckSquare, Loader2, RefreshCw } from 'lucide-react';
import { api } from '../api/client.js';
import { useAuth } from '../context/AuthContext.jsx';
import StatusBadge from '../components/StatusBadge.jsx';
import FeedbackBanner from '../components/FeedbackBanner.jsx';

export default function MyTasksPage() {
  const { user, isAdmin } = useAuth();
  const [tasks, setTasks] = useState([]);
  const [loading, setLoading] = useState(true);
  const [feedback, setFeedback] = useState(null);

  async function loadTasks() {
    setLoading(true);
    try {
      const res = await api.getMyTasks();
      setTasks(res);
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message || 'Could not load your tasks.' });
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    loadTasks();
  }, []);

  async function handleStatusChange(taskId, nextStatus) {
    setFeedback(null);
    try {
      await api.updateTaskStatus(taskId, nextStatus);
      await loadTasks();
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
          text: `All subtasks finished! "${updated.title}" automatically moved to Done.`,
        });
      }
      await loadTasks();
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message });
    }
  }

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">My Assigned Tasks</h1>
          <p className="page-subtitle">
            {isAdmin
              ? 'Showing all workspace tasks (Admin role).'
              : `Tasks assigned to your seat (${user?.assigned_seat_label || 'none'}) or table (${user?.assigned_table_name || 'none'}).`}
          </p>
        </div>
        <button type="button" className="btn btn-secondary btn-sm" onClick={loadTasks}>
          <RefreshCw size={15} /> Refresh
        </button>
      </div>

      {feedback && <FeedbackBanner variant={feedback.variant}>{feedback.text}</FeedbackBanner>}

      {loading ? (
        <div className="loading-state">
          <Loader2 size={20} className="spinner" />
          <span>Loading your assigned tasks...</span>
        </div>
      ) : tasks.length === 0 ? (
        <div className="card empty-state">
          <CheckSquare size={32} />
          <div className="empty-state-title">No tasks assigned to you</div>
          <p>When an admin assigns a task to your seat or table, it will appear here.</p>
        </div>
      ) : (
        <div className="two-col-grid">
          {tasks.map((task) => {
            const pct =
              task.subtask_total > 0
                ? Math.round((task.subtask_completed / task.subtask_total) * 100)
                : 0;
            const assignmentLabel =
              task.assignment_type === 'group'
                ? `Group · ${task.table_name}`
                : `Seat · ${task.seat_label}`;

            return (
              <div key={task.id} className="card" style={{ marginTop: 0 }}>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', gap: 10 }}>
                  <h2 className="card-title">{task.title}</h2>
                  <StatusBadge status={task.status} />
                </div>
                <p className="card-description" style={{ marginBottom: 10 }}>
                  {task.description || 'No description.'}
                </p>

                <div className="task-meta-row">
                  <span className="badge badge-neutral">{task.room_name}</span>
                  <StatusBadge status={task.assignment_type} label={assignmentLabel} />
                </div>

                {task.subtask_total > 0 && (
                  <>
                    <div className="progress-bar-wrap">
                      <div className="progress-label">
                        <span>Subtask progress</span>
                        <span>{task.subtask_completed}/{task.subtask_total} ({pct}%)</span>
                      </div>
                      <div className="progress-track">
                        <div className="progress-fill" style={{ width: `${pct}%` }} />
                      </div>
                    </div>
                    <div className="subtask-list">
                      {task.subtasks.map((sub) => (
                        <label key={sub.id} className="subtask-item">
                          <input
                            type="checkbox"
                            checked={sub.is_completed === 1}
                            onChange={() => handleToggleSubtask(sub.id, sub.is_completed === 1)}
                          />
                          <span className={sub.is_completed === 1 ? 'subtask-done' : ''}>{sub.title}</span>
                        </label>
                      ))}
                    </div>
                  </>
                )}

                <div className="btn-row" role="group" aria-label={`Status controls for ${task.title}`}>
                  {['todo', 'in_progress', 'done'].map((st) => (
                    <button
                      key={st}
                      type="button"
                      className={`btn btn-sm ${task.status === st ? 'btn-primary' : 'btn-secondary'}`}
                      onClick={() => handleStatusChange(task.id, st)}
                    >
                      {st === 'todo' ? 'To do' : st === 'in_progress' ? 'In progress' : 'Done'}
                    </button>
                  ))}
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
