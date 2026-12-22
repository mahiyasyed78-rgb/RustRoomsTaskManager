# AI Work Log — RustRoomsTaskManager

> **Note:** This document records the AI tools, development approach, corrections, testing, and learning outcomes during the project.

## 1. AI Tools Used

- **Antigravity** (AI coding assistant) for Rust toolchain setup, Axum/SQLx/SQLite architecture, frontend React/Vite development, integration tests, CI workflow, and documentation drafting.

## 2. Representative Prompts

1. **Requirements prompt**: _"Build the complete Rust Rooms & Task Manager inside `C:\Users\DELL\OneDrive\Desktop\practical test\RustRoomsTaskManager` using Rust + Axum + SQLx + SQLite and React + Vite, with Admin/User roles, room/table/seat management, floor-plan view, Kanban board, automatic subtask completion sync, backend-enforced permissions, automated Rust tests, GitHub Actions CI, and complete documentation."_

2. **Testing and refinement prompt**: _"Review the application, identify backend and frontend errors, verify the task management functionality, test Admin and User permissions, and fix any issues found."_

## 3. Corrections / Decisions Made

- Avoided SQLx compile-time `query!` macros in favor of runtime `sqlx::query` / `sqlx::query_as` so the project compiles cleanly without requiring a live `DATABASE_URL` during `cargo check` or CI builds.
- Quoted the SQLite table name `"tables"` consistently because `TABLE` is a reserved SQL keyword.
- Enforced strict `CHECK` constraints in SQLite so group tasks must reference `table_id` (not `seat_id`) and individual tasks must reference `seat_id` (not `table_id`).
- Reviewed the AI-generated task permission logic and corrected the implementation to ensure that users cannot perform admin-only operations.

## 4. Verification Performed

- Installed and verified Rust toolchain (`rustc 1.100.1`, `cargo 1.100.1`, `rustup 1.29.3`, target `stable-x86_64-pc-windows-msvc`) and Visual Studio 2022 Build Tools (`MSVC 14.44.35207` + Windows 10 SDK `10.0.26100.0`).
- Ran `cargo fmt --check` in `backend/` — **passed**.
- Ran `cargo check --all-targets` in `backend/` — **passed**.
- Ran `cargo test` in `backend/` — **4 passed, 0 failed** (covering permissions, subtask sync, Kanban/floor-plan consistency, CRUD, cascade delete, and restart persistence).
- Built frontend production bundle (`npm run build`) — **passed**.
- Manual checks:
  - Started the Rust backend and React frontend.
  - Checked whether the application opened successfully in the browser.
  - Tested room and table management.
  - Checked task creation and status updates.
  - Verified the Kanban board and floor-plan display.

## 5. Rust Concepts Learned

- Learned Rust basics, including ownership, borrowing, structs, enums, and error handling.
- Understood how Axum handles HTTP requests and routes.
- Learned how SQLx connects Rust applications with SQLite.
- Understood how database migrations work.
- Learned how to write backend integration tests.

## 6. Approximate Active Time

- [Enter your actual approximate development time, for example: 12 hours 30 minutes.]