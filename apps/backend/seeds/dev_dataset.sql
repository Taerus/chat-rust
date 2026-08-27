INSERT INTO users (id, login, display_name, created_at, updated_at)
VALUES
    ('a0eebc99-9c0b-4ef8-bb6d-6bb9bd380a11', 'alice', 'Alice Dupont', NOW(), NOW()),
    ('b2eebc99-9c0b-4ef8-bb6d-6bb9bd380a22', 'bob', 'Bob Martin', NOW(), NOW()),
    ('c3eebc99-9c0b-4ef8-bb6d-6bb9bd380a33', 'charlie', 'Charlie Dev', NOW(), NOW())
ON CONFLICT (id) DO NOTHING;