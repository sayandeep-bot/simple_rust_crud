-- Add migration script here
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- Up migration
ALTER TABLE users
ALTER COLUMN id SET DATA TYPE uuid USING (gen_random_uuid());

-- optional: set default
ALTER TABLE users
ALTER COLUMN id SET DEFAULT gen_random_uuid();
