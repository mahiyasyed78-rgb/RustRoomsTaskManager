import React, { useEffect, useState } from 'react';
import { Building2, Plus, Armchair, Loader2, Layers, Edit3, Trash2, Check, X } from 'lucide-react';
import { api } from '../api/client.js';
import { useAuth } from '../context/AuthContext.jsx';
import FeedbackBanner from '../components/FeedbackBanner.jsx';

export default function RoomsPage() {
  const { isAdmin } = useAuth();
  const [rooms, setRooms] = useState([]);
  const [detailsById, setDetailsById] = useState({});
  const [loading, setLoading] = useState(true);
  const [feedback, setFeedback] = useState(null);

  const [newRoomName, setNewRoomName] = useState('');
  const [newRoomDesc, setNewRoomDesc] = useState('');
  const [editingRoomId, setEditingRoomId] = useState(null);
  const [editRoomName, setEditRoomName] = useState('');
  const [editRoomDesc, setEditRoomDesc] = useState('');
  const [tableForms, setTableForms] = useState({});
  const [seatForms, setSeatForms] = useState({});

  async function loadAll() {
    setLoading(true);
    try {
      const roomSummaries = await api.getRooms();
      setRooms(roomSummaries);
      const detailEntries = await Promise.all(
        roomSummaries.map(async (r) => [r.id, await api.getRoom(r.id)]),
      );
      setDetailsById(Object.fromEntries(detailEntries));
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message || 'Could not load rooms.' });
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    loadAll();
  }, []);

  async function handleCreateRoom(event) {
    event.preventDefault();
    setFeedback(null);
    try {
      const created = await api.createRoom({ name: newRoomName.trim(), description: newRoomDesc.trim() });
      setNewRoomName('');
      setNewRoomDesc('');
      setFeedback({ variant: 'success', text: `Room "${created.name}" created.` });
      await loadAll();
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message || 'Could not create room.' });
    }
  }

  function startEditRoom(room) {
    setEditingRoomId(room.id);
    setEditRoomName(room.name);
    setEditRoomDesc(room.description || '');
  }

  async function handleSaveRoom(event, roomId) {
    event.preventDefault();
    setFeedback(null);
    try {
      const updated = await api.updateRoom(roomId, {
        name: editRoomName.trim(),
        description: editRoomDesc.trim(),
      });
      setEditingRoomId(null);
      setFeedback({ variant: 'success', text: `Room "${updated.name}" updated.` });
      await loadAll();
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message || 'Could not update room.' });
    }
  }

  async function handleDeleteRoom(room) {
    if (!window.confirm(`Delete room "${room.name}" and all its tables, seats, and tasks?`)) {
      return;
    }
    setFeedback(null);
    try {
      await api.deleteRoom(room.id);
      setFeedback({ variant: 'success', text: `Room "${room.name}" deleted.` });
      await loadAll();
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message || 'Could not delete room.' });
    }
  }

  async function handleCreateTable(event, roomId) {
    event.preventDefault();
    setFeedback(null);
    const form = tableForms[roomId] || { name: '', capacity: 2 };
    try {
      const created = await api.createTable(roomId, {
        name: form.name.trim(),
        capacity: Number(form.capacity) || 2,
      });
      setTableForms((prev) => ({ ...prev, [roomId]: { name: '', capacity: 2 } }));
      setFeedback({ variant: 'success', text: `Table "${created.name}" added.` });
      await loadAll();
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message || 'Could not add table.' });
    }
  }

  async function handleCreateSeat(event, tableId) {
    event.preventDefault();
    setFeedback(null);
    const label = (seatForms[tableId] || '').trim();
    try {
      const created = await api.createSeat(tableId, { label });
      setSeatForms((prev) => ({ ...prev, [tableId]: '' }));
      setFeedback({ variant: 'success', text: `Seat "${created.label}" added.` });
      await loadAll();
    } catch (err) {
      setFeedback({ variant: 'danger', text: err.message || 'Could not add seat.' });
    }
  }

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Room Management</h1>
          <p className="page-subtitle">
            View rooms, named tables, and seats. Admins can add new rooms, tables (2+ seats capacity), and seats.
          </p>
        </div>
      </div>

      {!isAdmin && (
        <FeedbackBanner variant="info">
          <strong>Read-only view:</strong> Only <strong>Admin</strong> users can create rooms, tables, and seats. The
          Rust backend rejects unauthorized write requests with HTTP 403.
        </FeedbackBanner>
      )}

      {feedback && <FeedbackBanner variant={feedback.variant}>{feedback.text}</FeedbackBanner>}

      {isAdmin && (
        <div className="card">
          <h2 className="card-title" style={{ marginBottom: 12 }}>Create New Room</h2>
          <form onSubmit={handleCreateRoom} className="form-row" style={{ alignItems: 'end' }}>
            <div className="form-group">
              <label htmlFor="room-name" className="form-label">Room Name</label>
              <input
                id="room-name"
                type="text"
                className="input"
                placeholder="e.g., Collaboration Lab"
                value={newRoomName}
                onChange={(e) => setNewRoomName(e.target.value)}
                required
              />
            </div>
            <div className="form-group">
              <label htmlFor="room-desc" className="form-label">Description</label>
              <input
                id="room-desc"
                type="text"
                className="input"
                placeholder="Short description of the workspace"
                value={newRoomDesc}
                onChange={(e) => setNewRoomDesc(e.target.value)}
              />
            </div>
            <div>
              <button type="submit" className="btn btn-primary">
                <Plus size={16} /> Create Room
              </button>
            </div>
          </form>
        </div>
      )}

      {loading ? (
        <div className="loading-state">
          <Loader2 size={20} className="spinner" />
          <span>Loading rooms and seating...</span>
        </div>
      ) : rooms.length === 0 ? (
        <div className="card empty-state">
          <Building2 size={32} />
          <div className="empty-state-title">No rooms found</div>
        </div>
      ) : (
        rooms.map((room) => {
          const detail = detailsById[room.id];
          const tables = detail?.tables || [];
          const tForm = tableForms[room.id] || { name: '', capacity: 2 };

          return (
            <div key={room.id} className="card">
              <div className="card-header">
                {editingRoomId === room.id ? (
                  <form
                    onSubmit={(e) => handleSaveRoom(e, room.id)}
                    className="form-row"
                    style={{ flex: 1, alignItems: 'end' }}
                  >
                    <div className="form-group">
                      <label htmlFor={`edit-room-name-${room.id}`} className="form-label">Room Name</label>
                      <input
                        id={`edit-room-name-${room.id}`}
                        type="text"
                        className="input"
                        value={editRoomName}
                        onChange={(e) => setEditRoomName(e.target.value)}
                        required
                      />
                    </div>
                    <div className="form-group">
                      <label htmlFor={`edit-room-desc-${room.id}`} className="form-label">Description</label>
                      <input
                        id={`edit-room-desc-${room.id}`}
                        type="text"
                        className="input"
                        value={editRoomDesc}
                        onChange={(e) => setEditRoomDesc(e.target.value)}
                      />
                    </div>
                    <div className="btn-row">
                      <button type="submit" className="btn btn-primary btn-sm">
                        <Check size={14} /> Save
                      </button>
                      <button type="button" className="btn btn-secondary btn-sm" onClick={() => setEditingRoomId(null)}>
                        <X size={14} /> Cancel
                      </button>
                    </div>
                  </form>
                ) : (
                  <>
                    <div>
                      <h2 className="card-title" style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                        <Building2 size={18} color="#0f766e" />
                        {room.name}
                      </h2>
                      <p className="card-description">{room.description || 'No description.'}</p>
                    </div>
                    <div className="btn-row">
                      <span className="badge badge-neutral">{room.table_count} tables</span>
                      <span className="badge badge-primary">{room.seat_count} seats</span>
                      {isAdmin && (
                        <>
                          <button
                            type="button"
                            className="icon-btn"
                            title="Edit room"
                            aria-label={`Edit ${room.name}`}
                            onClick={() => startEditRoom(room)}
                          >
                            <Edit3 size={14} />
                          </button>
                          <button
                            type="button"
                            className="icon-btn"
                            title="Delete room"
                            aria-label={`Delete ${room.name}`}
                            onClick={() => handleDeleteRoom(room)}
                          >
                            <Trash2 size={14} color="#b91c1c" />
                          </button>
                        </>
                      )}
                    </div>
                  </>
                )}
              </div>

              {tables.length === 0 ? (
                <p className="card-description" style={{ marginBottom: 12 }}>No tables added to this room yet.</p>
              ) : (
                <div className="two-col-grid" style={{ marginBottom: isAdmin ? 16 : 0 }}>
                  {tables.map((table) => (
                    <div key={table.id} className="room-detail-box" style={{ marginBottom: 0 }}>
                      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 8 }}>
                        <strong style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                          <Layers size={15} /> {table.name}
                        </strong>
                        <span className="badge badge-neutral">
                          {table.seats.length} / {table.capacity} seats
                        </span>
                      </div>

                      <div className="btn-row" style={{ marginBottom: isAdmin ? 10 : 0 }}>
                        {table.seats.length === 0 ? (
                          <span style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>No seats yet.</span>
                        ) : (
                          table.seats.map((seat) => (
                            <span key={seat.id} className="seat-pill">
                              <Armchair size={13} /> {seat.label}
                            </span>
                          ))
                        )}
                      </div>

                      {isAdmin && (
                        <form onSubmit={(e) => handleCreateSeat(e, table.id)} style={{ display: 'flex', gap: 8, marginTop: 8 }}>
                          <input
                            type="text"
                            className="input"
                            aria-label={`New seat label for ${table.name}`}
                            placeholder="New seat label (e.g. Seat C1)"
                            value={seatForms[table.id] || ''}
                            onChange={(e) => setSeatForms((prev) => ({ ...prev, [table.id]: e.target.value }))}
                            required
                            style={{ padding: '6px 10px', fontSize: '0.84rem' }}
                          />
                          <button type="submit" className="btn btn-secondary btn-sm">
                            <Plus size={14} /> Add Seat
                          </button>
                        </form>
                      )}
                    </div>
                  ))}
                </div>
              )}

              {isAdmin && (
                <form
                  onSubmit={(e) => handleCreateTable(e, room.id)}
                  className="form-row"
                  style={{ alignItems: 'end', paddingTop: 12, borderTop: '1px solid var(--border)' }}
                >
                  <div className="form-group">
                    <label htmlFor={`table-name-${room.id}`} className="form-label">Add Table to {room.name}</label>
                    <input
                      id={`table-name-${room.id}`}
                      type="text"
                      className="input"
                      placeholder="e.g., Table Gamma"
                      value={tForm.name}
                      onChange={(e) =>
                        setTableForms((prev) => ({ ...prev, [room.id]: { ...tForm, name: e.target.value } }))
                      }
                      required
                    />
                  </div>
                  <div className="form-group">
                    <label htmlFor={`table-cap-${room.id}`} className="form-label">Capacity (min 2)</label>
                    <input
                      id={`table-cap-${room.id}`}
                      type="number"
                      min={2}
                      max={50}
                      className="input"
                      value={tForm.capacity}
                      onChange={(e) =>
                        setTableForms((prev) => ({ ...prev, [room.id]: { ...tForm, capacity: e.target.value } }))
                      }
                    />
                  </div>
                  <div>
                    <button type="submit" className="btn btn-secondary">
                      <Plus size={15} /> Add Table
                    </button>
                  </div>
                </form>
              )}
            </div>
          );
        })
      )}
    </div>
  );
}
