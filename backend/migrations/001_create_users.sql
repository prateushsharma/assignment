CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),

    name VARCHAR(100) NOT NULL,
    email VARCHAR(255) NOT NULL,
    password_hash TEXT NOT NULL,

    role VARCHAR(20) NOT NULL,

    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,

    CONSTRAINT users_role_check
        CHECK (role IN ('ADMIN', 'STAFF')),

    CONSTRAINT users_name_not_empty
        CHECK (length(trim(name)) > 0),

    CONSTRAINT users_email_not_empty
        CHECK (length(trim(email)) > 0)
);

CREATE UNIQUE INDEX users_email_unique_idx
    ON users (lower(email));
