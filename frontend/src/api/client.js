const API_BASE = import.meta.env.VITE_API_BASE_URL || '/api';
const TOKEN_KEY = 'rust_rooms_auth_token';

export function getStoredToken() {
  return localStorage.getItem(TOKEN_KEY) || '';
}

export function setStoredToken(token) {
  if (token) {
    localStorage.setItem(TOKEN_KEY, token);
  } else {
    localStorage.removeItem(TOKEN_KEY);
  }
}

async function request(path, options = {}) {
  const token = getStoredToken();
  const headers = {
    'Content-Type': 'application/json',
    ...(options.headers || {}),
  };
  if (token) {
    headers.Authorization = `Bearer ${token}`;
  }

  const response = await fetch(`${API_BASE}${path}`, {
    ...options,
    headers,
  });

  const data = await response.json().catch(() => ({}));
  if (!response.ok) {
    const error = new Error(data?.error || `Request failed with status ${response.status}.`);
    error.status = response.status;
    error.code = data?.code;
    throw error;
  }
  return data;
}

export const api = {
  // Auth
  login: (username, password) =>
    request('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ username, password }),
    }),
  me: () => request('/me'),
  listUsers: () => request('/users'),

  // Rooms, Tables, Seats & Floor Plan
  getRooms: () => request('/rooms'),
  createRoom: (payload) =>
    request('/rooms', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  getRoom: (id) => request(`/rooms/${id}`),
  updateRoom: (id, payload) =>
    request(`/rooms/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(payload),
    }),
  deleteRoom: (id) =>
    request(`/rooms/${id}`, {
      method: 'DELETE',
    }),
  createTable: (roomId, payload) =>
    request(`/rooms/${roomId}/tables`, {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  createSeat: (tableId, payload) =>
    request(`/tables/${tableId}/seats`, {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  getFloorPlan: (roomId) => request(`/rooms/${roomId}/floor-plan`),

  // Tasks & Subtasks
  getTasks: (roomId) => request(roomId ? `/tasks?room_id=${roomId}` : '/tasks'),
  getMyTasks: () => request('/me/tasks'),
  getTask: (id) => request(`/tasks/${id}`),
  createTask: (payload) =>
    request('/tasks', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  updateTask: (id, payload) =>
    request(`/tasks/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(payload),
    }),
  deleteTask: (id) =>
    request(`/tasks/${id}`, {
      method: 'DELETE',
    }),
  updateTaskStatus: (id, status) =>
    request(`/tasks/${id}/status`, {
      method: 'PATCH',
      body: JSON.stringify({ status }),
    }),
  createSubtask: (taskId, title) =>
    request(`/tasks/${taskId}/subtasks`, {
      method: 'POST',
      body: JSON.stringify({ title }),
    }),
  updateSubtask: (subtaskId, payload) =>
    request(`/subtasks/${subtaskId}`, {
      method: 'PATCH',
      body: JSON.stringify(payload),
    }),
};
