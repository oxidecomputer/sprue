-- Record the claim extensions that each request asked to have included in its
-- token. Requests made before this column existed asked for none.
ALTER TABLE token_request ADD COLUMN claim_extensions JSONB NOT NULL DEFAULT '[]'::jsonb;
