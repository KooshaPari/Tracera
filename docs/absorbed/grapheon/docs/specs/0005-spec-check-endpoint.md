# Spec 0005: Spec check endpoint

## Endpoint

```
HTTP method /api/v1/...
```

## Request

```json
{
  "field": "type"
}
```

## Response

```json
{
  "field": "type"
}
```

## Status codes

| Code | Meaning |
|---|---|
| 200 | OK |
| 400 | Bad request (validation error) |
| 401 | Unauthorized (missing or invalid token) |
| 403 | Forbidden (insufficient scope) |
| 404 | Not found |
| 413 | Payload too large |
| 422 | Unprocessable entity (semantic error) |
| 429 | Too many requests (rate limited) |
| 500 | Internal server error |
| 503 | Service unavailable (graceful shutdown) |

## Validation

- Field `field` is required
- Field `field` must match pattern `pattern`
- Field `field` is bounded by `min ≤ value ≤ max`

## Authorization

The endpoint requires bearer token authentication. The required scope is `scope`. The token is verified in a tower middleware. The middleware rejects tokens with an invalid signature, an expired expiration, or an insufficient scope. The middleware emits a 401 for invalid tokens and a 403 for insufficient scope. The token is a JWT with a `scope` claim.

## Rate limiting

The endpoint is rate-limited per caller. The default rate limit is `rate` requests per minute per caller. The caller is identified by the `X-Forwarded-For` header (if present) or by the source IP. The rate limiter is a token-bucket algorithm; the bucket is per-caller. The rate limiter is in-memory. A multi-instance deployment would need a shared rate limiter (e.g. Redis), which is not implemented at v1. The rate limiter emits a 429 response with a `Retry-After` header when the rate limit is exceeded.

## Idempotency

Write endpoints accept an `Idempotency-Key` header. The header value is a UUID. The server caches the response for 24 hours; a duplicate request with the same key returns the cached response. The cache is in-memory. The cache is per-endpoint. The cache is not shared across instances. The cache is lost on process restart. The cache key is the `Idempotency-Key` header value; the cache value is the response body and status code.

## Caching

The response is cached for `cache_ttl` seconds under the `cache_key`. The cache is invalidated on writes. The cache is in-memory. A multi-instance deployment would need a shared cache, which is not implemented at v1. The cache key is the request path + query parameters + relevant headers.

## Versioning

The endpoint is part of the v1 API. The version is in the path prefix `/api/v1/`. A breaking change requires a new v2 prefix. A non-breaking change (adding an endpoint, adding a field) is allowed in v1.

## Examples

```bash
# Example request
curl -X POST https://grapheon.tailnet/api/v1/endpoint \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{}'
```

```json
// Example response
{
  "result": "value"
}
```

## Errors

Errors are returned as JSON objects with a `code`, a `message`, and a `remediation` field. The `code` is a stable string; the `message` is a human-readable string; the `remediation` is a human-readable suggestion. The `code` is also included in the `X-Error-Code` response header so the caller can read it without parsing the body.

## Body

POST /api/v1/governance/spec-check. Accepts {iteration_id, force_recompute?}. Returns a list of {spec_id, satisfied, evidence_count, evidence_ids, satisfaction_score}. The endpoint reads the iteration and the spec, computes the satisfaction, and writes the result to the spec_satisfaction table. The endpoint is idempotent. The result is cached for 60 seconds. The endpoint is the AI-DD grade enforcement point.

The endpoint is documented in the OpenAPI spec at `/api/v1/openapi.json` and the Swagger UI at `/api/v1/docs`. The OpenAPI spec is generated from the Rust code using `utoipa` annotations. The spec is committed to the repository at `docs/api/openapi.json`. The spec is the source of truth for the API contract.

## See also

- `docs/adrs/` — architectural decisions
- `docs/journeys/` — user-flow walkthroughs
- `docs/runbooks/` — operational runbooks
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
