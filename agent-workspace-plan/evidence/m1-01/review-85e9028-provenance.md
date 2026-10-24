# Provenance for review-85e9028.md

- **Author:** Sol, read-only reviewer, not the builder. The parent coordinator
  relayed the review to native Claude builder session
  `eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37` for archival only.
- **Reviewed commit:** `85e902859fe2e4e01fda82ea8bfdcbb33ae48c41` (INTAKE-02
  CORS backend, parent `c8fcff3`).
- **Supplied source SHA-256:**
  `68b9630c767e21e078e25dd7bf1759a4e754242ce35b22fa1294ea8e69844b83`. The
  builder wrote the text exactly as supplied, ending with a single newline, but
  has no hashing command and did not recompute it. The coordinator should
  verify the hash before committing.
- **Hash verified later by root, independently:** the archived file is
  exactly 5384 bytes, SHA-256
  `68b9630c767e21e078e25dd7bf1759a4e754242ce35b22fa1294ea8e69844b83`, which
  matches the supplied source.
- **Disposition:** the parent and root accept **only** the bounded durable
  intake (`c8fcff3`) and the bounded CORS backend (`85e9028`). This is not
  M1, M0, M0-05, Linux or native-ownership completion.
- **The two P3 notes are addressed in the same change:**
  - The `evidence/m1-01/README.md` banner now points to both accepted reviews.
  - `tests/cors_preflight.rs` now also asserts the
    `Access-Control-Request-Headers` token in `Vary`.
- **Not supplied to the builder:** the reviewer's own artifacts
  (`captured-command-summary.json`, `reviewed-manifest.json`, `snapshot/`).
