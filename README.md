# Task management

## Backend

Rust REST API with Axum, PostgreSQL, Redis and email-based two-factor authentication.

### Quick start

```bash
bash scripts/setup-backend.sh
cd backend
cargo run --locked
```

- [Backend documentation](backend/README.md)
- [Swagger UI](http://localhost:8080/swagger-ui)
- [OpenAPI specification](backend/openapi.json)

### Automated verification

```bash
bash scripts/test-backend.sh
```

## Frontend

Keep the API running. In another terminal run `cd frontend && npm ci && npm run dev`.
Open http://localhost:5173. The [backend guide](backend/README.md) lists the
development credentials and steps for validating the five-task workflow.
