ALTER TABLE users RENAME COLUMN name TO full_name;
ALTER TABLE users RENAME COLUMN password_hash TO hashed_password;
ALTER TABLE tasks RENAME COLUMN created_by TO created_by_id;
ALTER TABLE tasks RENAME COLUMN assigned_to TO assigned_to_id;
ALTER TABLE tasks
    ADD COLUMN status TEXT NOT NULL DEFAULT 'todo'
        CHECK (status IN ('todo', 'in_progress', 'done')),
    ADD COLUMN priority TEXT NOT NULL DEFAULT 'medium'
        CHECK (priority IN ('high', 'medium', 'low'));

-- Preserve the seeded user's ID, existing credentials and assignments.
UPDATE users SET email = 'jamesbond@example.com', updated_at = now()
WHERE lower(email) = 'james@example.com' AND full_name = 'James Bond'
  AND role = 'STAFF'
  AND NOT EXISTS (SELECT 1 FROM users WHERE lower(email) = 'jamesbond@example.com');

UPDATE users SET task_cache_version = task_cache_version + 1;
