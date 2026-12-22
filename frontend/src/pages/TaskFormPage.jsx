import React, { useEffect, useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router-dom';
import { Loader2, Plus, Save, ArrowLeft, Trash2 } from 'lucide-react';
import { api } from '../api/client.js';
import { useAuth } from '../context/AuthContext.jsx';
import FeedbackBanner from '../components/FeedbackBanner.jsx';

export default function TaskFormPage() {
  const { id } = useParams();
  const isEditing = Boolean(id);
  const { isAdmin } = useAuth();
  const navigate = useNavigate();

  const [rooms, setRooms] = useState([]);
  const [roomDetails, setRoomDetails] = useState(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [feedback, setFeedback] = useState(null);

  const [title, setTitle] = useState('');
  const [description, setDescription] = useState('');
  const [status, setStatus] = useState('todo');
  const [roomId, setRoomId] = useState('');
  const [assignmentType, setAssignmentType] = useState('group');
  const [tableId, setTableId] = useState('');
  const [seatId, setSeatId] = useState('');

  const [draftSubtasks, setDraftSubtasks] = useState([]);
  const [newSubtaskTitle, setNewSubtaskTitle] = useState('');
  const [existingSubtasks, setExistingSubtasks] = useState([]);

  async function loadRoomDetail(targetRoomId) {
    if (!targetRoomId) {
      setRoomDetails(null);
      return;
    }
    const detail = await api.getRoom(targetRoomId);
    setRoomDetails(detail);
    return detail;
  }

  useEffect(() => {
    let active = true;
    async function init() {
      setLoading(true);
      try {
        const roomList = await api.getRooms();
        if (!active) return;
        setRooms(roomList);

        if (isEditing) {
          const task = await api.getTask(id);
          if (!active) return;
          setTitle(task.title);
          setDescription(task.description);
          setStatus(task.status);
          setRoomId(String(task.room_id));
          setAssignmentType(task.assignment_type);
          setTableId(task.table_id ? String(task.table_id) : '');
          setSeatId(task.seat_id ? String(task.seat_id) : '');
          setExistingSubtasks(task.subtasks || []);
          await loadRoomDetail(String(task.room_id));
        } else if (roomList.length > 0) {
          const firstRoomId = String(roomList[0].id);
          setRoomId(firstRoomId);
          const detail = await loadRoomDetail(firstRoomId);
          if (detail?.tables?.length > 0) {
            setTableId(String(detail.tables[0].id));
            if (detail.tables[0].seats?.length > 0) {
              setSeatId(String(detail.tables[0].seats[0].id));
            }
          }
        }
      } catch (err) {
        if (active) setFeedback({ variant: 'danger', text: err.message });
      } finally {
        if (active) setLoading(false);
      }
    }
    init();
    return () => {
      active = false;
    };
  }, [id, isEditing]);

  async function handleRoomChange(nextRoomId) {
    setRoomId(nextRoomId);
    const detail = await loadRoomDetail(nextRoomId);
    if (detail?.tables?.length > 0) {
      setTableId(String(detail.tables[0].id));
      setSeatId(detail.tables[0].seats?.length > 0 ? String(detail.tables[0].seats[0].id) : '');
    } else {
      setTableId('');
      setSeatId('');
    }
  }

  function addDraftSubtask() {
    const trimmed = newSubtaskTitle.trim();
    if (!trimmed) return;
    setDraftSubtasks((prev) => [...prev, trimmed]);
    setNewSubtaskTitle('');
  }

  async function handleAddExistingSubtask() {
    const trimmed = newSubtaskTitle.trim();
    if (!trimmed) return;
    setFeedback(null);
    try {
      const updated = await api.createSubtask(id, trimmed);
      setExistingSubtasks(updated.subtasks || []);
      setStatus(updated.status);
      setNewSubtaskTitle('');
      setFeedback({ variant: 'success', text: 'Subtask added to task.' });
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message });
    }
  }

  async function handleSubmit(event) {
    event.preventDefault();
    setFeedback(null);
    setSaving(true);
    try {
      const payload = {
        room_id: Number(roomId),
        title: title.trim(),
        description: description.trim(),
        status,
        assignment_type: assignmentType,
        table_id: assignmentType === 'group' ? Number(tableId) : null,
        seat_id: assignmentType === 'individual' ? Number(seatId) : null,
      };

      if (isEditing) {
        await api.updateTask(id, payload);
        setFeedback({ variant: 'success', text: 'Task updated successfully.' });
      } else {
        await api.createTask({
          ...payload,
          subtasks: draftSubtasks,
        });
        navigate('/kanban');
      }
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message || 'Could not save task.' });
    } finally {
      setSaving(false);
    }
  }

  if (!isAdmin) {
    return (
      <div>
        <div className="page-header">
          <h1 className="page-title">Task Creation &amp; Editing</h1>
        </div>
        <FeedbackBanner variant="warning">
          <strong>Admin Only:</strong> Regular users cannot create or reassign tasks. Use{' '}
          <Link to="/my-tasks">My Assigned Tasks</Link> or <Link to="/kanban">Kanban Board</Link> to update your
          authorized tasks and subtasks.
        </FeedbackBanner>
      </div>
    );
  }

  if (loading) {
    return (
      <div className="loading-state">
        <Loader2 size={20} className="spinner" />
        <span>Loading task editor...</span>
      </div>
    );
  }

  const tables = roomDetails?.tables || [];
  const allSeats = tables.flatMap((t) =>
    t.seats.map((s) => ({ ...s, tableName: t.name })),
  );

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">{isEditing ? `Edit Task #${id}` : 'Create New Task'}</h1>
          <p className="page-subtitle">
            Assign group tasks to tables or individual tasks to seats, with optional subtasks.
          </p>
        </div>
        <Link to="/kanban" className="btn btn-secondary">
          <ArrowLeft size={16} /> Back to Kanban
        </Link>
      </div>

      {feedback && <FeedbackBanner variant={feedback.variant}>{feedback.text}</FeedbackBanner>}

      <div className="card">
        <form onSubmit={handleSubmit} className="form-stack">
          <div className="form-group">
            <label htmlFor="task-title" className="form-label">Task Title</label>
            <input
              id="task-title"
              type="text"
              className="input"
              placeholder="e.g., Inspect Table Alpha Projectors"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              required
            />
          </div>

          <div className="form-group">
            <label htmlFor="task-desc" className="form-label">Description</label>
            <textarea
              id="task-desc"
              className="textarea"
              placeholder="Describe what needs to be completed."
              value={description}
              onChange={(e) => setDescription(e.target.value)}
            />
          </div>

          <div className="form-row">
            <div className="form-group">
              <label htmlFor="task-room" className="form-label">Room</label>
              <select
                id="task-room"
                className="select"
                value={roomId}
                onChange={(e) => handleRoomChange(e.target.value)}
                required
              >
                {rooms.map((r) => (
                  <option key={r.id} value={String(r.id)}>
                    {r.name}
                  </option>
                ))}
              </select>
            </div>

            <div className="form-group">
              <label htmlFor="task-type" className="form-label">Assignment Type</label>
              <select
                id="task-type"
                className="select"
                value={assignmentType}
                onChange={(e) => setAssignmentType(e.target.value)}
              >
                <option value="group">Group (Table)</option>
                <option value="individual">Individual (Seat)</option>
              </select>
            </div>

            {assignmentType === 'group' ? (
              <div className="form-group">
                <label htmlFor="task-table" className="form-label">Assigned Table</label>
                <select
                  id="task-table"
                  className="select"
                  value={tableId}
                  onChange={(e) => setTableId(e.target.value)}
                  required
                >
                  {tables.map((t) => (
                    <option key={t.id} value={String(t.id)}>
                      {t.name}
                    </option>
                  ))}
                </select>
              </div>
            ) : (
              <div className="form-group">
                <label htmlFor="task-seat" className="form-label">Assigned Seat</label>
                <select
                  id="task-seat"
                  className="select"
                  value={seatId}
                  onChange={(e) => setSeatId(e.target.value)}
                  required
                >
                  {allSeats.map((s) => (
                    <option key={s.id} value={String(s.id)}>
                      {s.tableName} — {s.label}
                    </option>
                  ))}
                </select>
              </div>
            )}

            <div className="form-group">
              <label htmlFor="task-status" className="form-label">Status</label>
              <select
                id="task-status"
                className="select"
                value={status}
                onChange={(e) => setStatus(e.target.value)}
              >
                <option value="todo">To do</option>
                <option value="in_progress">In progress</option>
                <option value="done">Done</option>
              </select>
            </div>
          </div>

          <div className="form-group" style={{ paddingTop: 10, borderTop: '1px solid var(--border)' }}>
            <label htmlFor="new-subtask" className="form-label">
              {isEditing ? 'Subtasks' : 'Optional Subtasks'}
            </label>
            <div style={{ display: 'flex', gap: 8 }}>
              <input
                id="new-subtask"
                type="text"
                className="input"
                placeholder="Enter subtask title"
                value={newSubtaskTitle}
                onChange={(e) => setNewSubtaskTitle(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') {
                    e.preventDefault();
                    if (isEditing) handleAddExistingSubtask();
                    else addDraftSubtask();
                  }
                }}
              />
              <button
                type="button"
                className="btn btn-secondary"
                onClick={isEditing ? handleAddExistingSubtask : addDraftSubtask}
              >
                <Plus size={15} /> Add Subtask
              </button>
            </div>

            {!isEditing && draftSubtasks.length > 0 && (
              <div className="subtask-list">
                {draftSubtasks.map((st, idx) => (
                  <div key={`${st}-${idx}`} className="subtask-item" style={{ justifyContent: 'space-between' }}>
                    <span>{st}</span>
                    <button
                      type="button"
                      className="icon-btn"
                      style={{ padding: 3 }}
                      aria-label={`Remove subtask ${st}`}
                      onClick={() => setDraftSubtasks((prev) => prev.filter((_, i) => i !== idx))}
                    >
                      <Trash2 size={13} />
                    </button>
                  </div>
                ))}
              </div>
            )}

            {isEditing && existingSubtasks.length > 0 && (
              <div className="subtask-list">
                {existingSubtasks.map((sub) => (
                  <div key={sub.id} className="subtask-item">
                    <span className={sub.is_completed === 1 ? 'subtask-done' : ''}>{sub.title}</span>
                  </div>
                ))}
              </div>
            )}
          </div>

          <div className="btn-row">
            <button type="submit" className="btn btn-primary" disabled={saving}>
              {saving ? (
                <>
                  <Loader2 size={16} className="spinner" />
                  Saving...
                </>
              ) : (
                <>
                  <Save size={16} />
                  {isEditing ? 'Save Changes' : 'Create Task'}
                </>
              )}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
