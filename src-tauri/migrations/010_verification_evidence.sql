ALTER TABLE runtime_commands ADD COLUMN evidence_json TEXT CHECK(evidence_json IS NULL OR json_valid(evidence_json));
ALTER TABLE agent_runs ADD COLUMN verification_review_json TEXT CHECK(verification_review_json IS NULL OR json_valid(verification_review_json));
