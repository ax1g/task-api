
INSERT INTO tasks (id, title, description, completed)
VALUES
    (
        gen_random_uuid(),
        'Learn Rust',
        'Study ownership, borrowing and lifetimes',
        false
    ),
    (
        gen_random_uuid(),
        'Build REST API',
        'Implement endpoints using Axum',
        true
    ),
    (
        gen_random_uuid(),
        'Learn PostgreSQL',
        'Practice SQL queries and database design',
        false
    ),
    (
        gen_random_uuid(),
        'Write integration tests',
        'Test API endpoints against PostgreSQL',
        false
    ),
    (
        gen_random_uuid(),
        'Deploy application',
        'Containerize and deploy the API',
        false
    )ON CONFLICT (id) DO UPDATE SET
        title = EXCLUDED.title,
        description = EXCLUDED.description,
        completed = EXCLUDED.completed;
