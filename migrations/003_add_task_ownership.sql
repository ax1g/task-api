ALTER TABLE tasks
ADD COLUMN user_id UUID REFERENCES users(id) ON DELETE CASCADE;

CREATE INDEX idx_tasks_user_created
ON tasks (user_id, created_at DESC, id DESC);
