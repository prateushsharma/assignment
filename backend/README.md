# Task Management API

A role-based task management REST API built with Rust and Axum.

## Technology stack

- Rust, Axum and Tokio
- PostgreSQL and SQLx
- Redis
- Argon2id password hashing
- JWT authentication
- Email-based two-factor authentication
- Docker Compose

## Getting started

Run from the repository root.

```bash
bash scripts/setup-backend.sh
cd backend
cargo run --locked
```

Database migrations run automatically during startup.

## Services

| Service | Address |
|---|---|
| API | http://localhost:8080 |
| Swagger UI | http://localhost:8080/swagger-ui |
| OpenAPI | http://localhost:8080/openapi.json |
| PostgreSQL | localhost:15432 |
| Redis | localhost:6379 |

## Development accounts

Initialize both accounts using POST /seed/users.

| Name | Email | Password | Role |
|---|---|---|---|
| Admin | admin@example.com | Admin@12345 | ADMIN |
| James Bond | jamesbond@example.com | James@12345 | STAFF |

These credentials are intended exclusively for local development.

## Authentication workflow

1. Submit email and password to POST /auth/login.
2. Receive a login challenge ID.
3. Retrieve the verification code from GET /dev/email-logs/latest.
4. Submit the challenge ID and code to POST /auth/verify-2fa.
5. Use the returned JWT as a Bearer token.

Verification codes expire after five minutes.
Access tokens expire after one hour.

## API endpoints

| Method | Endpoint | Access |
|---|---|---|
| GET | /health | Public |
| GET | /ready | Public |
| POST | /seed/users | Development |
| POST | /auth/login | Public |
| POST | /auth/verify-2fa | Public |
| GET | /auth/me | Authenticated |
| GET | /dev/email-logs/latest | Development |
| GET | /users/staff | Admin |
| POST | /tasks | Admin |
| GET | /tasks | Admin |
| POST | /tasks/assign | Admin |
| PATCH | /tasks/{id} | Admin |
| GET | /tasks/view-my-tasks | Authenticated |

## Caching

Assigned tasks are cached in Redis for 60 seconds.

Cache entries are scoped to authenticated users. Task assignment
updates the affected users' cache versions within the database
transaction.

Responses include cache metadata indicating whether the task list
was retrieved from PostgreSQL or Redis.

## Automated tests

Run from the repository root.

```bash
bash scripts/test-backend.sh
```

The test runner creates isolated PostgreSQL and Redis containers
and verifies authentication, authorization, bulk assignment,
cache invalidation, CORS and API documentation.

## Development limitations

Email delivery is simulated using a local development mailbox.
Swagger UI requires internet access to load its external assets.

Development endpoints must remain disabled outside local development.
Production deployment requires a real email delivery provider.

## Shutdown

```bash
docker compose down
```

## Validation run

Use a fresh database for exact counts. Seed the accounts and sign in as Admin.
Create five tasks. Leave status at `todo` and choose high, medium and low for
the three tasks you plan to assign. Select those tasks and assign to James Bond.
Sign out, then sign in as jamesbond@example.com. The initial list request
populates the cache. Try creating a task to confirm HTTP 403, then use Refresh
within 60 seconds. Check `summary.total_assigned_tasks` and `cache.hit` in the
network response. Reloading the whole page clears the in-memory login.

The personal list reports lowercase roles and assignee email. Login retains
uppercase roles and admin operations use UUIDs. PATCH /tasks/{id} accepts
title, description, status (todo, in_progress, done), or priority (high,
medium, low). Successful edits invalidate the assigned user's cache.

The local mailbox holds only the latest message in process memory for up to
five minutes. Redis stores a keyed digest for each expiring challenge.
