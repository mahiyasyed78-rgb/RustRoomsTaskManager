import React, { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { Armchair, Loader2, Map, RefreshCw, Layers } from 'lucide-react';
import { api } from '../api/client.js';
import StatusBadge from '../components/StatusBadge.jsx';
import FeedbackBanner from '../components/FeedbackBanner.jsx';

function StatusDots({ counts }) {
  return (
    <div className="status-dots" title={`To do: ${counts.todo}, In progress: ${counts.in_progress}, Done: ${counts.done}`}>
      <span className="dot dot-todo" />
      <span style={{ fontSize: '0.72rem' }}>{counts.todo}</span>
      <span className="dot dot-in_progress" />
      <span style={{ fontSize: '0.72rem' }}>{counts.in_progress}</span>
      <span className="dot dot-done" />
      <span style={{ fontSize: '0.72rem' }}>{counts.done}</span>
    </div>
  );
}

export default function FloorPlanPage() {
  const [rooms, setRooms] = useState([]);
  const [selectedRoomId, setSelectedRoomId] = useState('');
  const [floorPlan, setFloorPlan] = useState(null);
  const [selection, setSelection] = useState(null); // { type: 'table' | 'seat', id: number }
  const [loading, setLoading] = useState(true);
  const [feedback, setFeedback] = useState(null);

  async function loadFloorPlan(roomId, keepSelection = true) {
    if (!roomId) return;
    setLoading(true);
    try {
      const fp = await api.getFloorPlan(roomId);
      setFloorPlan(fp);
      if (!keepSelection && fp.tables.length > 0) {
        setSelection({ type: 'table', id: fp.tables[0].id });
      }
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message || 'Could not load floor plan.' });
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    api
      .getRooms()
      .then((res) => {
        setRooms(res);
        if (res.length > 0) {
          const firstId = String(res[0].id);
          setSelectedRoomId(firstId);
          loadFloorPlan(firstId, false);
        } else {
          setLoading(false);
        }
      })
      .catch((err) => {
        setFeedback({ variant: 'danger', text: err.message });
        setLoading(false);
      });
  }, []);

  async function handleStatusChange(taskId, status) {
    setFeedback(null);
    try {
      await api.updateTaskStatus(taskId, status);
      await loadFloorPlan(selectedRoomId, true);
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message });
    }
  }

  async function handleToggleSubtask(subtaskId, currentCompleted) {
    setFeedback(null);
    try {
      await api.updateSubtask(subtaskId, { is_completed: !currentCompleted });
      await loadFloorPlan(selectedRoomId, true);
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message });
    }
  }

  let selectedTitle = 'Select a table or seat';
  let selectedSubtitle = 'Click any table surface (group tasks) or seat (individual tasks) on the floor plan.';
  let selectedTasks = [];

  if (floorPlan && selection) {
    if (selection.type === 'table') {
      const t = floorPlan.tables.find((tb) => tb.id === selection.id);
      if (t) {
        selectedTitle = `${t.name} (Group Tasks)`;
        selectedSubtitle = `Assigned directly to ${t.name}. Total incl. seats: ${t.total_counts.total} tasks.`;
        selectedTasks = t.group_tasks;
      }
    } else if (selection.type === 'seat') {
      for (const t of floorPlan.tables) {
        const s = t.seats.find((st) => st.id === selection.id);
        if (s) {
          selectedTitle = `${s.label} · ${t.name} (Individual Tasks)`;
          selectedSubtitle = s.assigned_user
            ? `Assigned seat holder: ${s.assigned_user}`
            : 'No user currently assigned to this seat.';
          selectedTasks = s.tasks;
          break;
        }
      }
    }
  }

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Floor-Plan View</h1>
          <p className="page-subtitle">
            Live SQLite view of tables, seats, task counts, and statuses — synchronized with the Kanban board.
          </p>
        </div>
        <div className="btn-row">
          <select
            aria-label="Select room"
            className="select"
            style={{ width: 'auto', minWidth: 200 }}
            value={selectedRoomId}
            onChange={(e) => {
              setSelectedRoomId(e.target.value);
              loadFloorPlan(e.target.value, false);
            }}
          >
            {rooms.map((r) => (
              <option key={r.id} value={String(r.id)}>
                {r.name}
              </option>
            ))}
          </select>
          <button type="button" className="btn btn-secondary btn-sm" onClick={() => loadFloorPlan(selectedRoomId, true)}>
            <RefreshCw size={15} /> Refresh
          </button>
        </div>
      </div>

      {feedback && <FeedbackBanner variant={feedback.variant}>{feedback.text}</FeedbackBanner>}

      {loading ? (
        <div className="loading-state">
          <Loader2 size={20} className="spinner" />
          <span>Loading floor plan...</span>
        </div>
      ) : !floorPlan ? (
        <div className="card empty-state">
          <Map size={32} />
          <div className="empty-state-title">No room available</div>
        </div>
      ) : (
        <div className="floorplan-layout">
          <div className="room-canvas">
            <div style={{ display: 'flex', flexWrap: 'wrap', justifyContent: 'space-between', alignItems: 'center', gap: 10, marginBottom: 16 }}>
              <div>
                <h2 style={{ margin: 0, fontSize: '1.18rem' }}>{floorPlan.room.name}</h2>
                <div style={{ fontSize: '0.82rem', color: 'var(--text-secondary)' }}>
                  {floorPlan.room.description}
                </div>
              </div>
              <div className="btn-row">
                <span className="badge badge-neutral">To do: {floorPlan.room_counts.todo}</span>
                <span className="badge badge-info">In progress: {floorPlan.room_counts.in_progress}</span>
                <span className="badge badge-success">Done: {floorPlan.room_counts.done}</span>
              </div>
            </div>

            {floorPlan.tables.length === 0 ? (
              <div className="empty-state">No tables in this room yet.</div>
            ) : (
              <div className="tables-grid">
                {floorPlan.tables.map((table) => {
                  const isTableSelected = selection?.type === 'table' && selection.id === table.id;
                  return (
                    <div key={table.id} className={`fp-table-box ${isTableSelected ? 'selected' : ''}`}>
                      <button
                        type="button"
                        className="fp-table-surface"
                        onClick={() => setSelection({ type: 'table', id: table.id })}
                      >
                        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8 }}>
                          <strong style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: '0.95rem' }}>
                            <Layers size={15} /> {table.name}
                          </strong>
                          <span className="badge badge-primary">{table.group_counts.total} group</span>
                        </div>
                        <StatusDots counts={table.group_counts} />
                      </button>

                      <div className="fp-seats-grid">
                        {table.seats.map((seat) => {
                          const isSeatSelected = selection?.type === 'seat' && selection.id === seat.id;
                          return (
                            <button
                              key={seat.id}
                              type="button"
                              className={`fp-seat-btn ${isSeatSelected ? 'selected' : ''}`}
                              onClick={() => setSelection({ type: 'seat', id: seat.id })}
                            >
                              <div style={{ display: 'flex', alignItems: 'center', gap: 5, fontWeight: 600, fontSize: '0.84rem' }}>
                                <Armchair size={14} /> {seat.label}
                              </div>
                              <div style={{ fontSize: '0.73rem', color: 'var(--text-muted)', marginTop: 2 }}>
                                {seat.assigned_user || 'Unassigned'}
                              </div>
                              <StatusDots counts={seat.counts} />
                            </button>
                          );
                        })}
                      </div>
                    </div>
                  );
                })}
              </div>
            )}
          </div>

          <div className="card">
            <h2 className="card-title">{selectedTitle}</h2>
            <p className="card-description" style={{ marginBottom: 14 }}>{selectedSubtitle}</p>

            {selectedTasks.length === 0 ? (
              <div className="empty-state" style={{ padding: '22px 12px' }}>
                <p style={{ margin: 0 }}>No tasks assigned to this selection.</p>
              </div>
            ) : (
              <div className="form-stack" style={{ gap: 12 }}>
                {selectedTasks.map((task) => {
                  const pct = task.subtask_total > 0 ? Math.round((task.subtask_completed / task.subtask_total) * 100) : 0;
                  return (
                    <div key={task.id} className="task-card">
                      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', gap: 8 }}>
                        <h3 className="task-card-title">{task.title}</h3>
                        <StatusBadge status={task.status} />
                      </div>
                      <p className="task-card-desc">{task.description || 'No description.'}</p>

                      {task.subtask_total > 0 && (
                        <>
                          <div className="progress-bar-wrap">
                            <div className="progress-label">
                              <span>Subtasks</span>
                              <span>{task.subtask_completed}/{task.subtask_total} ({pct}%)</span>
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
                        <div className="btn-row">
                          {['todo', 'in_progress', 'done'].map((st) => (
                            <button
                              key={st}
                              type="button"
                              className={`btn btn-xs ${task.status === st ? 'btn-primary' : 'btn-secondary'}`}
                              onClick={() => handleStatusChange(task.id, st)}
                            >
                              {st === 'todo' ? 'To do' : st === 'in_progress' ? 'In progress' : 'Done'}
                            </button>
                          ))}
                        </div>
                      ) : (
                        <span className="badge badge-neutral">Read-only (not assigned to you)</span>
                      )}
                    </div>
                  );
                })}
              </div>
            )}

            <div style={{ marginTop: 14, paddingTop: 12, borderTop: '1px solid var(--border)' }}>
              <Link to="/kanban" className="btn btn-secondary btn-sm">
                View Same Tasks on Kanban Board
              </Link>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
