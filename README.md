# Daylog — Daily Tracker for Windows

A lightweight, offline-first daily habit and activity tracker built for Windows using Rust.

## Vision

Daylog is a simple desktop app for tracking daily habits, reviewing personal progress, and writing short daily notes. It should be quick to open, easy to use, and avoid unnecessary complexity.

### Core principles

- **Offline-first:** no account, cloud, or server required.
- **Lightweight:** small footprint and fast startup.
- **Simple UX:** logging progress should take seconds.
- **Persistent history:** past daily entries remain accessible.
- **Windows-focused:** designed for a desktop Windows workflow.

## Proposed Tech Stack

| Component | Technology | Purpose |
|---|---|---|
| Language | Rust | Core application |
| GUI | egui | Desktop UI |
| App framework | eframe | Run the egui desktop application |
| Database | SQLite | Local persistence |
| SQLite library | rusqlite | Database access |
| Charts | egui_plot | Statistics and visualizations |
| Packaging | Windows executable | Distribution |

## MVP Features

### 1. Daily Dashboard

- Show today's date.
- Show daily progress (completed / total habits).
- List active habits.
- Check or uncheck a habit.
- Show a daily completion percentage.

### 2. Habit Management

- Create habits.
- Edit habit name and description.
- Archive or deactivate habits.
- Avoid deleting historical completion records when a habit is archived.

### 3. Habit History

- Record completion status per habit and date.
- Browse past entries.
- Calendar view with daily completion indicators.

### 4. Daily Notes

- Write a short note for each date.
- Save notes locally.
- Reopen and edit past notes.

### 5. Statistics

- Daily and weekly completion rate.
- Habit-specific completion history.
- Current and longest streak (optional, after MVP).
- Simple charts.

## Future Features

- Windows system tray.
- Start with Windows (optional setting).
- Reminders and notifications.
- Export data to CSV or JSON.
- Backup and restore.
- Custom themes.
- Keyboard shortcuts.

## Database Design

SQLite database stored locally.

### `habits`

Stores the habit definitions.

| Column | Type | Description |
|---|---|---|
| id | INTEGER PRIMARY KEY | Unique habit identifier |
| name | TEXT NOT NULL | Habit name |
| description | TEXT | Optional details |
| created_at | TEXT NOT NULL | Creation timestamp |
| is_active | INTEGER NOT NULL DEFAULT 1 | Whether habit is active |

### `habit_logs`

Stores completion records for each habit and date.

| Column | Type | Description |
|---|---|---|
| id | INTEGER PRIMARY KEY | Unique log identifier |
| habit_id | INTEGER NOT NULL | References `habits.id` |
| date | TEXT NOT NULL | Local date, format `YYYY-MM-DD` |
| completed | INTEGER NOT NULL DEFAULT 0 | 0 = incomplete, 1 = complete |

Recommended constraint: `UNIQUE(habit_id, date)` to avoid duplicate daily records for the same habit.

### `daily_notes`

Stores daily journal notes.

| Column | Type | Description |
|---|---|---|
| id | INTEGER PRIMARY KEY | Unique note identifier |
| date | TEXT NOT NULL UNIQUE | Local date, format `YYYY-MM-DD` |
| content | TEXT NOT NULL DEFAULT '' | Note content |

## Relationship

```mermaid
erDiagram
    HABITS ||--o{ HABIT_LOGS : tracks
    HABITS {
        integer id PK
        string name
        string description
        string created_at
        integer is_active
    }
    HABIT_LOGS {
        integer id PK
        integer habit_id FK
        string date
        integer completed
    }
    DAILY_NOTES {
        integer id PK
        string date UK
        string content
    }
```

## Project Structure (Target)

```text
daily_tracker/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── models/
│   │   ├── habit.rs
│   │   └── daily_log.rs
│   ├── db/
│   │   ├── connection.rs
│   │   ├── migrations.rs
│   │   └── habit_repository.rs
│   ├── views/
│   │   ├── dashboard.rs
│   │   ├── calendar.rs
│   │   └── statistics.rs
│   └── services/
│       └── habit_service.rs
```

> Start small. This is the target structure, not a requirement to create every module on day one.

## Development Roadmap

### Phase 1 — Application Skeleton

- [ ] Initialize Rust project.
- [ ] Add eframe / egui dependencies.
- [ ] Create the main desktop window.
- [ ] Implement basic layout and navigation.
- [ ] Set up error handling.

### Phase 2 — SQLite

- [ ] Add rusqlite.
- [ ] Determine a local database location under Windows AppData.
- [ ] Create database connection module.
- [ ] Create schema and migrations.
- [ ] Verify data survives application restarts.

### Phase 3 — Habit CRUD

- [ ] Create a habit.
- [ ] Display active habits.
- [ ] Edit a habit.
- [ ] Archive a habit.
- [ ] Add repository and service layers.

### Phase 4 — Daily Tracking

- [ ] Resolve today's date consistently.
- [ ] Toggle completion status.
- [ ] Persist completion records.
- [ ] Display completion progress.
- [ ] Prevent duplicate logs for a habit/date.

### Phase 5 — Calendar and Notes

- [ ] Browse dates.
- [ ] Display completion status for selected date.
- [ ] Add or edit daily notes.
- [ ] Load historical logs.

### Phase 6 — Statistics

- [ ] Calculate daily completion percentage.
- [ ] Calculate weekly completion rate.
- [ ] Display habit-specific history.
- [ ] Add streak calculations.
- [ ] Add simple charts.

### Phase 7 — Windows Polish

- [ ] Add system tray support.
- [ ] Add optional startup behavior.
- [ ] Add reminders.
- [ ] Add export and backup.
- [ ] Package and test Windows executable.

## Suggested Architecture

Keep UI, business logic, and persistence separate.

- **Views:** rendering and UI interactions.
- **Services:** application rules and calculations.
- **Repositories:** database queries and persistence.
- **Models:** domain data structures.
- **DB module:** connection setup and migrations.

A UI interaction should call a service, which uses a repository to access the database. Avoid embedding SQL queries directly in UI code.

## MVP Definition of Done

The MVP is complete when a user can:

1. Open Daylog on Windows.
2. Create, edit, and archive habits.
3. See habits for the current day.
4. Mark habits as complete or incomplete.
5. Close and reopen the application without losing data.
6. Browse previous days.
7. Write and edit daily notes.

## Notes

- Use local dates (`YYYY-MM-DD`) for daily records and be consistent about timezone handling.
- Archived habits should retain their history.
- Prefer database migrations over ad hoc schema changes.
- Keep the MVP focused; reminders, tray integration, and advanced statistics can come later.


<div align="center">
  <sub>Developed by <strong>Bronie67</strong></sub>
  <br>
  <sub>Built with Rust 🦀</sub>
</div>