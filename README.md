<<<<<<< HEAD
# RustRoomsTaskManager

A standalone full-stack **Rooms, Tasks & Floor-Plan Management** application built with **Rust + Axum + SQLx + SQLite** on the backend and **React + Vite + JavaScript + CSS** on the frontend.

All business logic, authentication, role-based access control, and subtask completion rules are enforced strictly inside the **Rust backend**.

---

## Features

- **Role-Based Access Control (Backend-Enforced)**
  - **Admin**: Create/view rooms, add tables (capacity ≥ 2) and seats, create/edit tasks and subtasks, assign group tasks to tables or individual tasks to seats, manage all tasks.
  - **Regular User**: View tasks assigned to their seat or seat's table, update statuses and complete/reopen subtasks only on authorized tasks. Unauthorized requests return `401 Unauthorized` or `403 Forbidden`.
- **Room Management**: Create rooms, named tables inside rooms, and seats inside tables.
- **Floor-Plan View**: Interactive room layout displaying tables, seats, task counts, and status indicator dots. Click any table (group tasks) or seat (individual tasks) to inspect and update its tasks.
- **Kanban Board**: Three columns (`To do`, `In progress`, `Done`) with room filtering, assignment badges, subtask progress bars, interactive checkboxes, and accessible status buttons.
- **Shared Live Data**: Both Kanban and Floor-Plan views query the exact same SQLite `tasks` and `subtasks` tables dynamically.
- **Automatic Subtask Completion Rule**:
  - Completing all subtasks automatically marks the parent task **`Done`**.
  - Reopening a completed subtask automatically moves a `Done` parent task back to **`In progress`** (or `To do` if 0 subtasks are completed).
  - Attempting to mark a task `Done` directly while subtasks remain incomplete returns `400 Bad Request`.
  - Tasks without subtasks can be marked `Done` directly.
- **My Assigned Tasks**: Focused view showing only tasks authorized for the logged-in user's seat or table (or all tasks for admins).

---

## Architecture

```text
React + Vite Frontend (http://localhost:5173)
        │  (/api proxied to 127.0.0.1:8080, Bearer token auth)
        ▼
Rust + Axum Backend (http://127.0.0.1:8080)
  ├── auth.rs          ── Argon2 password hashing, HMAC-SHA256 tokens, AuthUser extractor
  ├── routes/auth.rs   ── POST /api/auth/login, GET /api/me, GET /api/users
  ├── routes/rooms.rs  ── Rooms, Tables, Seats & Floor-Plan APIs
  ├── routes/tasks.rs  ── Tasks, Subtasks, Permissions & Auto-Status Sync
  └── db.rs + SQLx     ── Migrations (0001_initial_schema.sql) + Seed Data
        │
        ▼
SQLite Database (backend/data/rooms_task_manager.db)
```

---

## Folder Structure

```text
RustRoomsTaskManager/
├── .github/workflows/ci.yml
├── .env.example
├── .gitignore
├── README.md
├── AI_WORK_LOG.md
├── backend/
│   ├── Cargo.toml
│   ├── migrations/
│   │   └── 0001_initial_schema.sql
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── config.rs
│   │   ├── db.rs
│   │   ├── error.rs
│   │   ├── models.rs
│   │   ├── auth.rs
│   │   └── routes/
│   │       ├── mod.rs
│   │       ├── auth.rs
│   │       ├── rooms.rs
│   │       └── tasks.rs
│   └── tests/
│       └── api_tests.rs
└── frontend/
    ├── package.json
    ├── index.html
    ├── vite.config.js
    └── src/
        ├── main.jsx
        ├── App.jsx
        ├── index.css
        ├── api/client.js
        ├── context/AuthContext.jsx
        ├── components/
        │   ├── Layout.jsx
        │   ├── ProtectedRoute.jsx
        │   ├── StatusBadge.jsx
        │   └── FeedbackBanner.jsx
        └── pages/
            ├── LoginPage.jsx
            ├── DashboardPage.jsx
            ├── RoomsPage.jsx
            ├── FloorPlanPage.jsx
            ├── KanbanPage.jsx
            ├── TaskFormPage.jsx
            └── MyTasksPage.jsx
```

---

## Prerequisites

- **Rust** (`rustc`, `cargo`, `rustup` — install on Windows via `winget install --id Rustlang.Rustup -e`)
- **MSVC C++ Build Tools** (or MinGW GNU toolchain) on Windows for linking Rust binaries and SQLite (`libsqlite3-sys`)
- **Node.js** `>= 20` (tested with `v24.18.0`) & **npm**

---

## Sample Test Login Credentials (Fictional Only)

Seeded automatically into SQLite when the database is empty:

| Role | Username | Email | Password | Assignment |
| --- | --- | --- | --- | --- |
| **Admin** | `admin` | `admin@demo.local` | `AdminPass123!` | Full access to all rooms, tables, seats, tasks |
| **Regular User** | `member` | `member@demo.local` | `MemberPass123!` | Assigned to **Seat A1** (**Table Alpha** in **Innovation Studio**) |

> Passwords are hashed with **Argon2** inside SQLite (`users.password_hash`). No real personal data is used.

---

## Database & Seed Data

- Migrations live in `backend/migrations/0001_initial_schema.sql` and run automatically at backend startup via `sqlx::migrate!("./migrations")`.
- Tables created with primary keys, foreign keys, `CHECK` constraints, and indexes:
  - `rooms`, `"tables"`, `seats`, `users`, `tasks`, `subtasks`.
- Default SQLite path: `backend/data/rooms_task_manager.db` (persists across restarts; ignored by Git).
- Automatic idempotent seed data (runs only when `users` table is empty):
  - **1 room**: `Innovation Studio`
  - **2 tables**: `Table Alpha` (capacity 2), `Table Beta` (capacity 2)
  - **4 seats**: `Seat A1`, `Seat A2` (Table Alpha); `Seat B1`, `Seat B2` (Table Beta)
  - **2 users**: `admin` and `member` (assigned to `Seat A1`)
  - **Group task on Table Alpha**: `Prepare Table Alpha Whiteboards` (`in_progress`, 2 subtasks: 1 done, 1 todo)
  - **Individual task on Seat A1**: `Verify Seat A1 Monitor Setup` (`todo`, 2 subtasks: both todo)
  - **Group task on Table Beta**: `Organize Table Beta Power Strips` (`todo` — useful to verify permission denial for `member`)

---

## Running Locally (Windows PowerShell)

### 1. Copy optional environment config
```powershell
cd "C:\Users\DELL\OneDrive\Desktop\practical test\RustRoomsTaskManager"
Copy-Item .env.example backend\.env
```

### 2. Start the Rust Backend (Terminal 1)
```powershell
cd "C:\Users\DELL\OneDrive\Desktop\practical test\RustRoomsTaskManager\backend"
cargo run
```

Backend URL: `http://127.0.0.1:8080` (Health check: `http://127.0.0.1:8080/api/health`)

### 3. Install & Start the React Frontend (Terminal 2)
```powershell
cd "C:\Users\DELL\OneDrive\Desktop\practical test\RustRoomsTaskManager\frontend"
npm install
npm run dev
```

Frontend URL: `http://localhost:5173`

> Vite proxies `/api/*` requests directly to `http://127.0.0.1:8080`.

---

## REST API Endpoints

| Method | Endpoint | Access | Description |
| --- | --- | --- | --- |
| `GET` | `/api/health` | Public | Server health check |
| `POST` | `/api/auth/login` | Public | Authenticate and receive Bearer token |
| `GET` | `/api/me` | Authenticated | Current user profile & seat/table assignment |
| `GET` | `/api/users` | Admin | List all users and seat assignments |
| `GET` | `/api/rooms` | Authenticated | List rooms with table/seat/task counts |
| `POST` | `/api/rooms` | Admin | Create a new room |
| `GET` | `/api/rooms/:id` | Authenticated | Room details with tables and seats |
| `PATCH` / `PUT` | `/api/rooms/:id` | Admin | Update room name or description |
| `DELETE` | `/api/rooms/:id` | Admin | Delete a room and cascade-delete its tables/seats/tasks |
| `POST` | `/api/rooms/:id/tables` | Admin | Add a named table (capacity ≥ 2) |
| `POST` | `/api/tables/:id/seats` | Admin | Add a seat to a table |
| `GET` | `/api/rooms/:id/floor-plan` | Authenticated | Floor-plan view with live counts & tasks |
| `GET` | `/api/tasks` | Authenticated | All tasks (optional `?room_id=`) with subtasks & `can_edit` |
| `POST` | `/api/tasks` | Admin | Create a group (table) or individual (seat) task |
| `GET` | `/api/tasks/:id` | Authenticated | Single task with subtasks |
| `PATCH` / `PUT` | `/api/tasks/:id` | Admin | Full task edit / reassignment |
| `DELETE` | `/api/tasks/:id` | Admin | Delete a task (and its subtasks) |
| `PATCH` | `/api/tasks/:id/status` | Admin / Assigned User | Update task status (`todo`, `in_progress`, `done`) |
| `POST` | `/api/tasks/:id/subtasks` | Admin | Add a subtask (auto-syncs parent status) |
| `PATCH` | `/api/subtasks/:id` | Admin / Assigned User | Complete/reopen subtask (auto-syncs parent task) |
| `GET` | `/api/me/tasks` | Authenticated | Tasks assigned to current user's seat/table (all for admin) |

---

## Testing Commands

```powershell
cd "C:\Users\DELL\OneDrive\Desktop\practical test\RustRoomsTaskManager\backend"
cargo fmt --check
cargo check
cargo test
```

Integration tests in `backend/tests/api_tests.rs` use an isolated in-memory SQLite database (`sqlite::memory:`) and verify:
1. **Permission denial**: Unauthenticated calls return `401`; regular users receive `403` when creating rooms, creating tasks, or updating unrelated Table Beta tasks.
2. **Subtask behavior**: Direct `Done` rejected while subtasks incomplete; completing all subtasks automatically marks parent `done`; reopening a subtask reopens parent to `in_progress`.
3. **State consistency**: Task status updates reflect identically in both Kanban (`GET /api/tasks`) and Floor-Plan (`GET /api/rooms/:id/floor-plan`) APIs.

---

## GitHub Actions CI

`.github/workflows/ci.yml` runs automatically on every `push` and `pull_request` to `main`/`master`:
- **Backend job**: Installs Rust + `rustfmt`, runs `cargo fmt --check`, `cargo check --all-targets`, and `cargo test`.
- **Frontend job**: Installs Node.js 24, runs `npm ci`, and verifies `npm run build`.

---

## Permissions & Security Design

- All permission checks run on the **Rust backend** via `AuthUser` extractor (which reloads the current user's role and `assigned_seat_id` from SQLite on every request) and `require_admin` / `can_user_modify_task` guards.
- Passwords are hashed using **Argon2**.
- Session tokens are signed with **HMAC-SHA256** and verified in constant time with expiration checking.
- SQLite foreign keys and `CHECK` constraints enforce data integrity at the database level (group tasks must have `table_id` only; individual tasks must have `seat_id` only).

---

## Known Limitations & Notes

- Uses fictional demo accounts for practical assessment evaluation; there is no public self-registration or password-reset email flow.
- Session tokens are stateless HMAC-signed bearer tokens (no server-side revocation table/refresh token rotation).
- Deleting rooms/tables/seats or reassigning user seats via UI is not included in the MVP scope.
- Set a strong random `AUTH_TOKEN_SECRET` in `backend/.env` before any non-local deployment.

---

## Push to a New GitHub Repository

```powershell
cd "C:\Users\DELL\OneDrive\Desktop\practical test\RustRoomsTaskManager"
git init
git add .
git commit -m "Initial commit: RustRoomsTaskManager"
git branch -M main
git remote add origin https://github.com/<YOUR_USERNAME>/<NEW_REPO_NAME>.git
git push -u origin main
```
=======
# RustRoomsTaskManager
>>>>>>> 17b6eebed27cffd96a6b13bd51ef3e1ba1f3412f
