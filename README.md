# Task Management System

A full-stack task management application built with **Rust, Axum, React and TypeScript**, featuring email-based two-factor authentication, role-based authorization, transactional task assignment and Redis-backed caching.

![Rust](https://img.shields.io/badge/Rust-2024-black?logo=rust)
![Axum](https://img.shields.io/badge/Axum-0.8-blue)
![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)
![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?logo=typescript&logoColor=white)
![PostgreSQL](https://img.shields.io/badge/PostgreSQL-17-4169E1?logo=postgresql&logoColor=white)
![Redis](https://img.shields.io/badge/Redis-7-DC382D?logo=redis&logoColor=white)
![Docker](https://img.shields.io/badge/Docker-Compose-2496ED?logo=docker&logoColor=white)

## Table of contents

- [Features](#features)
- [Quick start](#quick-start)
- [Development credentials](#development-credentials)
- [Validation workflow](#validation-workflow)
- [Expected API response](#expected-api-response)
- [Architecture](#architecture)
- [Technology stack](#technology-stack)
- [Project structure](#project-structure)
- [API reference](#api-reference)
- [Authentication](#authentication)
- [Database design](#database-design)
- [Caching strategy](#caching-strategy)
- [Testing](#testing)
- [Configuration](#configuration)
- [Design decisions](#design-decisions)
- [Development limitations](#development-limitations)

## Features

### Authentication and authorization

- Email and password authentication
- Email-based two-factor authentication
- Six-digit, single-use verification codes
- Expiring authentication challenges
- JWT access tokens
- Argon2id password hashing
- Role-based access control
- Login rate limiting

### Task management

- Administrator dashboard
- Task creation with title, description, status and priority
- Transactional bulk task assignment
- Staff dashboard with user-specific task retrieval
- Task updates through the REST API
- Server-side permission enforcement

### Infrastructure

- PostgreSQL persistence
- Redis-backed task caching
- Automatic database migrations
- User-specific cache invalidation
- Structured HTTP request logging
- Health and dependency readiness endpoints
- Interactive Swagger documentation
- Isolated automated integration tests

## Quick start

### Prerequisites

| Dependency | Requirement |
|---|---|
| Rust | Recent stable release with edition 2024 support |
| Cargo | Included with Rust |
| Node.js | 22 or newer recommended |
| npm | Included with Node.js |
| Docker | Running Docker Engine |
| Docker Compose | Compose plugin |
| OpenSSL | Development secret generation |
| Python 3 | Integration tests |
| Bash and curl | Setup and verification scripts |

PostgreSQL and Redis run inside Docker containers. Separate local installations are unnecessary.

### 1. Clone the repository

```bash
git clone https://github.com/prateushsharma/assignment.git
cd assignment
```

### 2. Initialize the backend

```bash
bash scripts/setup-backend.sh
```

The setup script:

- Generates local authentication secrets.
- Creates the backend environment configuration when missing.
- Starts PostgreSQL and Redis.
- Waits for infrastructure readiness.
- Builds the Rust application.

### 3. Start the Rust API

```bash
cd backend
cargo run --locked
```

Database migrations execute automatically during application startup.

Keep this terminal running.

### 4. Start the frontend

Open another terminal from the repository root.

```bash
cd frontend
npm ci
npm run dev
```

Open **[http://localhost:5173](http://localhost:5173)**.

### Local services

| Service | Address |
|---|---|
| React frontend | http://localhost:5173 |
| Rust API | http://127.0.0.1:8080 |
| Swagger UI | http://127.0.0.1:8080/swagger-ui |
| OpenAPI specification | http://127.0.0.1:8080/openapi.json |
| Health endpoint | http://127.0.0.1:8080/health |
| Readiness endpoint | http://127.0.0.1:8080/ready |
| PostgreSQL | 127.0.0.1:15432 |
| Redis | 127.0.0.1:6379 |

### Verify backend connectivity

```bash
curl -s http://127.0.0.1:8080/ready | python3 -m json.tool
```

Expected response:

```json
{
  "status": "ready",
  "postgres": true,
  "redis": true
}
```

## Development credentials

Initialize the development accounts using the **Initialize demo accounts** button on the login screen.

Alternatively, execute:

```bash
curl -X POST http://127.0.0.1:8080/seed/users
```

| Name | Email | Password | Role |
|---|---|---|---|
| Admin | admin@example.com | Admin@12345 | Admin |
| James Bond | jamesbond@example.com | James@12345 | Staff |

Account initialization is idempotent. Repeated calls preserve existing accounts.

> These credentials are intended exclusively for local development and assignment validation.

## Validation workflow

Start with an empty task list to reproduce the exact assignment counts.

The complete workflow can be performed through the React frontend. Swagger UI and curl are also available for independent API verification.

### Step 1 — Initialize users

Click **Initialize demo accounts** on the login screen.

The backend creates Admin and James Bond.

### Step 2 — Start Admin authentication

Enter the Admin credentials and click **Continue**.

The backend validates the password and returns a login challenge.

```json
{
  "login_challenge_id": "550e8400-e29b-41d4-a716-446655440000",
  "message": "Verification code sent",
  "expires_in": 300
}
```

An access token is issued only after successful verification.

### Step 3 — Retrieve the verification code

Click **Load code from email log**.

Alternatively, retrieve the development email through:

```bash
curl -s http://127.0.0.1:8080/dev/email-logs/latest
```

The application generates the verification code dynamically.

### Step 4 — Verify Admin authentication

Click **Verify and sign in**.

The API validates the challenge, consumes the verification code and returns a JWT access token.

The frontend opens the administrator dashboard.

### Step 5 — Create exactly five tasks

Create the following example tasks through the administrator dashboard.

| Task | Status | Priority |
|---|---|---|
| Review project requirements | To do | High |
| Prepare API documentation | To do | Medium |
| Update development checklist | To do | Low |
| Review deployment configuration | To do | Medium |
| Schedule team meeting | To do | Low |

These are suggested validation inputs. All tasks are created through the Rust API and persisted in PostgreSQL.

### Step 6 — Assign exactly three tasks

Select the first three tasks using their checkboxes.

Choose **James Bond** from the staff dropdown and click **Assign**.

The administrator dashboard should display:

| Metric | Expected count |
|---|---:|
| Total tasks | 5 |
| Assigned tasks | 3 |
| Unassigned tasks | 2 |

### Step 7 — Start James Bond authentication

Sign out of the Admin account.

Enter James Bond's credentials and retrieve his verification code from the development email log.

### Step 8 — Verify James Bond authentication

Complete two-factor verification.

The frontend opens the staff dashboard using James Bond's JWT.

### Step 9 — Verify authorization enforcement

Enter a task title under **Check permissions** and click **Try creating a task**.

The frontend submits an authenticated request to `POST /tasks`.

Expected HTTP status:

```http
HTTP/1.1 403 Forbidden
```

Expected response:

```json
{
  "error": {
    "code": "FORBIDDEN",
    "message": "Insufficient permissions"
  }
}
```

The frontend displays the permission error.

The database should still contain exactly five tasks.

### Step 10 — Verify assigned tasks

James Bond's dashboard should display exactly three assigned tasks, including their priorities and statuses.

The frontend retrieves these records from:

```http
GET /tasks/view-my-tasks
Authorization: Bearer <JAMES_BOND_TOKEN>
```

### Step 11 — Verify Redis caching

The initial dashboard request populates the user-specific task cache.

Click **Refresh** within 60 seconds.

The frontend should display:

```text
redis · cache.hit = true
```

The same three assigned tasks should remain visible.

## Expected API response

The following example illustrates the response structure for James Bond after three tasks have been assigned.

```json
{
  "user": {
    "email": "jamesbond@example.com",
    "role": "staff"
  },
  "tasks": [
    {
      "id": "58c48ce5-d857-4d20-9372-92e384aa8b1f",
      "title": "Review project requirements",
      "status": "todo",
      "priority": "high",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "f45bd476-a281-47c7-a330-7479090277de",
      "title": "Prepare API documentation",
      "status": "todo",
      "priority": "medium",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "bb40b577-bdac-4f7c-b5d2-d194a544ac42",
      "title": "Update development checklist",
      "status": "todo",
      "priority": "low",
      "assigned_to": "jamesbond@example.com"
    }
  ],
  "summary": {
    "total_assigned_tasks": 3
  },
  "cache": {
    "hit": false
  }
}
```

A subsequent identical request within the cache lifetime returns the same task data with:

```json
{
  "cache": {
    "hit": true
  }
}
```

Task identifiers, titles, priorities, assignments and summary counts are derived from application data.

## Architecture

The application follows a modular monolith architecture. The React frontend communicates with a Rust REST API that owns authentication, authorization and task management.

```mermaid
flowchart TD
    UI[React and Vite]
    API[Axum REST API]
    AUTH[Authentication and RBAC]
    TASKS[Task Management]
    REPO[Repository Layer]
    PG[(PostgreSQL)]
    REDIS[(Redis)]
    MAIL[Development Email Log]

    UI -->|HTTP and JSON| API
    API --> AUTH
    API --> TASKS
    AUTH --> REPO
    TASKS --> REPO
    REPO --> PG
    AUTH -->|OTP challenges and rate limits| REDIS
    TASKS -->|Task cache| REDIS
    AUTH --> MAIL
```

### Backend responsibilities

| Layer | Responsibility |
|---|---|
| HTTP handlers | Request extraction and response serialization |
| Authentication extractors | JWT validation and role enforcement |
| Services | Business rules and validation |
| Repositories | SQL queries and database transactions |
| Infrastructure | PostgreSQL and Redis connections |
| Application state | Shared dependencies and authentication configuration |
| Error handling | Consistent application error responses |

### Frontend responsibilities

- Authentication forms and verification flow
- JWT-based authenticated API requests
- Administrator and staff dashboards
- Task creation and selection
- Bulk assignment
- Loading, error, success and empty states
- Cache metadata visualization

The frontend uses a dedicated API client. Vite proxies development requests through `/api` to the Rust server.

## Technology stack

| Category | Technology | Purpose |
|---|---|---|
| Backend | Rust | Application implementation |
| HTTP framework | Axum | REST API routing |
| Async runtime | Tokio | Asynchronous execution |
| Database | PostgreSQL 17 | Persistent relational storage |
| Database access | SQLx | Database queries and migrations |
| Cache | Redis 7 | Task caching and authentication challenges |
| Password hashing | Argon2id | Password protection |
| Authentication | JWT | Authenticated requests |
| Serialization | Serde | JSON serialization |
| Observability | tracing | Structured application logs |
| Frontend | React | Component-based UI |
| Language | TypeScript | Typed frontend development |
| Build tooling | Vite | Development server and production builds |
| Infrastructure | Docker Compose | Reproducible local services |
| API documentation | OpenAPI and Swagger UI | Interactive endpoint exploration |

## Project structure

```text
assignment/
├── backend/
│   ├── migrations/
│   ├── src/
│   │   ├── auth/
│   │   ├── dev/
│   │   ├── infrastructure/
│   │   ├── tasks/
│   │   ├── users/
│   │   ├── config.rs
│   │   ├── error.rs
│   │   ├── lib.rs
│   │   ├── main.rs
│   │   └── state.rs
│   ├── tests/
│   │   ├── health.rs
│   │   └── workflow.py
│   ├── Cargo.toml
│   ├── Cargo.lock
│   ├── openapi.json
│   ├── swagger.html
│   └── .env.example
├── frontend/
│   ├── src/
│   │   ├── api.ts
│   │   ├── Brand.tsx
│   │   ├── Login.tsx
│   │   ├── Workspace.tsx
│   │   ├── main.tsx
│   │   └── style.css
│   ├── package.json
│   ├── package-lock.json
│   └── vite.config.ts
├── scripts/
│   ├── setup-backend.sh
│   └── test-backend.sh
├── docker-compose.yml
└── README.md
```

## API reference

Interactive documentation is available at [Swagger UI](http://127.0.0.1:8080/swagger-ui).

The complete API specification is included in [backend/openapi.json](backend/openapi.json).

### Authentication

| Method | Endpoint | Access | Purpose |
|---|---|---|---|
| POST | `/auth/login` | Public | Validate credentials and initiate 2FA |
| POST | `/auth/verify-2fa` | Challenge | Verify OTP and issue JWT |
| GET | `/auth/me` | Authenticated | Retrieve authenticated identity |

### Tasks and users

| Method | Endpoint | Access | Purpose |
|---|---|---|---|
| POST | `/tasks` | Admin | Create a task |
| GET | `/tasks` | Admin | Retrieve all tasks |
| PATCH | `/tasks/{id}` | Admin | Update task fields |
| POST | `/tasks/assign` | Admin | Assign selected tasks |
| GET | `/tasks/view-my-tasks` | Authenticated | Retrieve assigned tasks |
| GET | `/users/staff` | Admin | Retrieve available staff members |

### Development and infrastructure

| Method | Endpoint | Purpose |
|---|---|---|
| POST | `/seed/users` | Initialize development accounts |
| GET | `/dev/email-logs/latest` | Retrieve the latest development email |
| GET | `/health` | Application liveness |
| GET | `/ready` | PostgreSQL and Redis readiness |
| GET | `/swagger-ui` | Interactive API documentation |
| GET | `/openapi.json` | OpenAPI specification |

### Example task creation

```bash
curl -X POST http://127.0.0.1:8080/tasks \
  -H "Authorization: Bearer $ADMIN_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Review project requirements",
    "description": "Review the functional requirements",
    "status": "todo",
    "priority": "high"
  }'
```

### Example bulk assignment

Replace the example UUIDs with actual identifiers returned by the API.

```bash
curl -X POST http://127.0.0.1:8080/tasks/assign \
  -H "Authorization: Bearer $ADMIN_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "task_ids": [
      "58c48ce5-d857-4d20-9372-92e384aa8b1f",
      "f45bd476-a281-47c7-a330-7479090277de",
      "bb40b577-bdac-4f7c-b5d2-d194a544ac42"
    ],
    "assigned_to": "17d2343e-0380-4718-8ab6-d69a1493fc31"
  }'
```

### Example assigned task retrieval

```bash
curl http://127.0.0.1:8080/tasks/view-my-tasks \
  -H "Authorization: Bearer $JAMES_BOND_TOKEN"
```

### Supported task values

| Field | Allowed values | Default |
|---|---|---|
| Status | `todo`, `in_progress`, `done` | `todo` |
| Priority | `high`, `medium`, `low` | `medium` |

### HTTP response codes

| Status | Meaning |
|---|---|
| 200 | Successful request |
| 201 | Task created |
| 400 | Invalid business input |
| 401 | Missing or invalid authentication |
| 403 | Insufficient permissions |
| 404 | Resource not found |
| 422 | Invalid JSON field structure or types |
| 429 | Authentication attempt limit exceeded |
| 500 | Internal application error |
| 503 | Required dependency unavailable |

## Authentication

Authentication consists of password verification followed by email-code verification.

```mermaid
sequenceDiagram
    participant U as User
    participant A as Rust API
    participant P as PostgreSQL
    participant R as Redis
    participant E as Email Log

    U->>A: Submit email and password
    A->>P: Retrieve user
    P-->>A: User and password hash
    A->>A: Verify Argon2id hash
    A->>A: Generate challenge and OTP
    A->>R: Store challenge with expiry
    A->>E: Deliver verification code
    A-->>U: Return challenge ID
    U->>E: Retrieve verification code
    E-->>U: Six-digit code
    U->>A: Submit challenge ID and code
    A->>R: Verify and consume challenge
    R-->>A: Verification successful
    A-->>U: Return JWT and user identity
```

### Authentication parameters

| Property | Configuration |
|---|---|
| Password hashing | Argon2id |
| Verification code | Six numeric digits |
| Verification code lifetime | 300 seconds |
| Maximum incorrect OTP attempts | 5 |
| Login rate limit | 10 attempts per email per minute |
| Challenge identifier | UUID v4 |
| OTP protection | HMAC-SHA256 digest |
| Access token | JWT |
| JWT signing algorithm | HS256 |
| JWT lifetime | 3600 seconds |

### Security implementation

- Passwords are stored as salted Argon2id hashes.
- JWT signing and OTP digest generation use separate secrets.
- Verification challenges expire automatically in Redis.
- Successful verification consumes the challenge atomically.
- Incorrect verification attempts are limited.
- Redis stores a keyed digest of the verification code.
- The development mailbox retains the readable code temporarily in application memory.
- Development-only routes are registered conditionally.
- Frontend authentication tokens remain in memory and are cleared on page reload or sign-out.
- Authenticated task retrieval derives the user identity from the JWT.

### Authorization matrix

| Operation | Admin | Staff |
|---|:---:|:---:|
| Sign in | Yes | Yes |
| Verify email code | Yes | Yes |
| View own assigned tasks | Yes | Yes |
| Create tasks | Yes | No |
| View all tasks | Yes | No |
| Update tasks | Yes | No |
| Assign tasks | Yes | No |
| List staff members | Yes | No |

Authorization is enforced by the Rust API through custom Axum request extractors.

## Database design

PostgreSQL stores users and tasks. Redis manages temporary authentication challenges and cached task lists.

```mermaid
erDiagram
    USERS ||--o{ TASKS : creates
    USERS o|--o{ TASKS : receives

    USERS {
        uuid id PK
        varchar full_name
        varchar email UK
        text hashed_password
        varchar role
        bigint task_cache_version
        timestamptz created_at
        timestamptz updated_at
    }

    TASKS {
        uuid id PK
        varchar title
        text description
        text status
        text priority
        uuid created_by_id FK
        uuid assigned_to_id FK
        timestamptz created_at
        timestamptz updated_at
    }
```

### Data integrity

- Case-insensitive email uniqueness
- UUID primary keys
- Foreign key constraints for creators and assignees
- Database constraints for supported roles, priorities and statuses
- Non-empty task title validation
- Indexed task assignment lookups
- Transactional bulk assignment
- Automatic, version-controlled migrations

### Temporary data

| Record | Storage | Lifetime |
|---|---|---|
| Login challenge | Redis | 5 minutes |
| Development email | Application memory | Up to 5 minutes |
| Login rate counter | Redis | 60 seconds |
| Assigned task cache | Redis | 60 seconds |

## Caching strategy

The assigned-task endpoint implements cache-aside with per-user cache versioning.

```mermaid
flowchart TD
    A[Authenticated request] --> B[Read user and cache version]
    B --> C[Look up Redis key]
    C --> D{Cache hit?}
    D -->|Yes| E[Return cached task list]
    D -->|No| F[Query assigned tasks]
    F --> G[Cache task list for 60 seconds]
    G --> H[Return database task list]
```

### Cache key format

```text
tasks:user:{user_id}:v{version}
```

Each authenticated user has an independent cache namespace.

### Cache invalidation

When an administrator assigns or updates a task:

1. The backend validates the requested operation.
2. PostgreSQL updates the affected task records.
3. The backend increments the affected users' cache versions.
4. The transaction commits.
5. Subsequent requests use the updated cache keys.
6. Older cache entries expire automatically.

Updating the task records and cache versions within the same database transaction prevents stale cache entries from becoming current again after assignment changes.

A cache hit still performs a lightweight user and version lookup in PostgreSQL while avoiding the assigned-task list query.

If task cache retrieval fails, the application falls back to PostgreSQL. Redis remains a required dependency for authentication challenges.

## Testing

### Complete backend verification

Execute from the repository root.

```bash
bash scripts/test-backend.sh
```

The test runner performs the following operations:

1. Checks Rust source formatting.
2. Runs Clippy with warnings treated as errors.
3. Executes Rust unit and integration tests.
4. Builds the application.
5. Starts isolated PostgreSQL and Redis containers.
6. Applies database migrations.
7. Starts a temporary API instance.
8. Executes HTTP workflow tests.
9. Removes temporary test containers.

The integration tests use dynamically allocated ports and isolated databases, preserving development data.

### Test coverage

| Area | Verification |
|---|---|
| Authentication | Valid and invalid credentials |
| Two-factor verification | Incorrect OTP and OTP reuse rejection |
| JWT | Token validation and unauthorized requests |
| User initialization | Idempotent account creation |
| Task creation | Exactly five persisted tasks |
| Bulk assignment | Exactly three assigned tasks |
| Transaction handling | Invalid assignment rollback |
| Authorization | Staff receives HTTP 403 |
| Task visibility | User-specific task retrieval |
| Response contract | User, task fields, summary and cache metadata |
| Redis caching | Cache miss followed by cache hit |
| Cache isolation | Independent user caches |
| Cache invalidation | Assignment and task updates |
| CORS | Allowed and untrusted origins |
| Documentation | OpenAPI and Swagger availability |

### Individual backend checks

```bash
cd backend

cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
```

### Frontend production build

```bash
cd frontend

npm ci
npm run build
```

## Configuration

Backend configuration is loaded from `backend/.env`.

A template is available in [backend/.env.example](backend/.env.example).

| Variable | Purpose |
|---|---|
| `APP_ADDR` | HTTP listening address |
| `APP_ENV` | Application environment |
| `DATABASE_URL` | PostgreSQL connection URL |
| `DATABASE_MAX_CONNECTIONS` | Connection pool limit |
| `REDIS_URL` | Redis connection URL |
| `JWT_SECRET` | JWT signing secret |
| `OTP_SECRET` | Verification code digest secret |
| `ADMIN_PASSWORD` | Development administrator password |
| `STAFF_PASSWORD` | Development staff password |
| `RUST_LOG` | Application logging configuration |

The setup script generates independent authentication secrets for new development environments.

The frontend development proxy defaults to `http://127.0.0.1:8080`. Set `API_TARGET` in `frontend/.env.local` to override the upstream address.

Keep local environment files outside version control.

## Design decisions

### Modular monolith

The application separates authentication, users, tasks and infrastructure into independent Rust modules within a single deployable API. This keeps deployment straightforward while maintaining clear responsibilities.

### PostgreSQL transactions

Bulk task assignment validates all requested task identifiers before committing changes. If any requested task is invalid, the transaction rolls back.

### Redis challenge consumption

Verification and challenge consumption execute atomically through Redis scripting. Concurrent verification requests cannot successfully reuse the same challenge.

### Version-based cache invalidation

The cache version is updated alongside assignment changes in PostgreSQL. Older cache entries remain inaccessible to subsequent requests and expire through their configured TTL.

### Shared application state

Axum application state provides handlers with reusable PostgreSQL connections, a Redis connection manager and authentication configuration.

### Role-based extractors

Reusable authentication and administrator extractors centralize authorization checks across protected endpoints.

## Development limitations

This implementation is configured for local assignment validation.

- Email delivery uses an in-memory development mailbox containing the latest verification email.
- Production deployment requires a configured email delivery provider.
- Swagger UI retrieves its pinned JavaScript and CSS assets from a CDN.
- Access tokens expire after one hour. Refresh tokens and immediate token revocation are outside the current scope.
- Development account initialization and email inspection must remain disabled in production.
- Task listing currently returns complete result sets without pagination.

## Troubleshooting

### Check infrastructure

```bash
docker compose ps
```

### Inspect service logs

```bash
docker compose logs postgres
docker compose logs redis
```

### Check port availability

```bash
ss -ltn | grep -E ':(15432|6379|8080|5173)\b'
```

### Inspect PostgreSQL

```bash
docker compose exec postgres \
  psql -U assignment -d assignment_db
```

### Verify Redis connectivity

```bash
docker compose exec redis redis-cli PING
```

Expected output:

```text
PONG
```

### Stop infrastructure

```bash
docker compose down
```

The PostgreSQL named volume is retained.

### Reset local development data

> Warning: This permanently removes the Docker Compose database volume and its stored users and tasks. Use it only when a fresh validation environment is required.

```bash
docker compose down -v
bash scripts/setup-backend.sh
```

Restart the backend and initialize the development accounts again.

---

## Author

**Prateush Sharma**

B.Tech, Computer Science and Engineering  
IIT (ISM) Dhanbad

[GitHub](https://github.com/prateushsharma) · [Portfolio](https://prateushsharma.in)
