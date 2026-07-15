# Spec 9417: OPTIONS /api/v1/blastradiusresults/{id}

## Endpoint

```
OPTIONS /api/v1/blastradiusresults/{id}
```

## Request

```json
{
  "id": "uuid",
  "name": "string",
  "description": "string",
  "metadata": {
    "key": "value"
  }
}
```

## Response (success — 200 OK)

```json
{
  "id": "uuid",
  "name": "string",
  "description": "string",
  "status": "active",
  "created_at": "2026-07-14T12:00:00Z",
  "updated_at": "2026-07-14T12:00:00Z",
  "version": 1
}
```

## Path parameters

| Name | Type | Required | Description |
|---|---|---|---|
| `id` | UUID | yes | The blastradiusresult identifier |

## Query parameters

| Name | Type | Required | Default | Description |
|---|---|---|---|---|
| `expand` | string | no |  | Comma-separated list of relations to inline |
| `fields` | string | no |  | Comma-separated list of fields to return |
| `limit` | integer | no | 50 | Maximum number of records (max 1000) |
| `offset` | integer | no | 0 | Offset for pagination |
| `cursor` | string | no |  | Opaque cursor for cursor pagination |
| `filter` | string | no |  | JSON-encoded filter expression |
| `sort` | string | no |  | Sort expression |
| `include_deleted` | boolean | no | false | Include soft-deleted records |

## Request body

```json
{
  "name": "string (required, 1-200 chars)",
  "description": "string (optional, 0-2000 chars)",
  "metadata": {
    "key": "value"
  },
  "tags": ["string"],
  "parent_id": "uuid (optional)"
}
```

## Response body

```json
{
  "id": "uuid",
  "name": "string",
  "description": "string",
  "status": "active",
  "metadata": {
    "key": "value"
  },
  "tags": ["string"],
  "parent_id": "uuid",
  "children_count": 0,
  "created_at": "2026-07-14T12:00:00Z",
  "updated_at": "2026-07-14T12:00:00Z",
  "version": 1,
  "etag": "W/\"1-abc123\""
}
```

## Status codes

| Code | Meaning | When |
|---|---|---|
| 200 | OK | Standard success response |
| 201 | Created | Resource was created (for POST) |
| 204 | No content | Success with no response body |
| 400 | Bad request | Validation failed |
| 401 | Unauthorized | Missing or invalid token |
| 403 | Forbidden | Insufficient scope |
| 404 | Not found | Resource does not exist |
| 409 | Conflict | Version mismatch on update |
| 413 | Payload too large | Body exceeds 1 MiB |
| 422 | Unprocessable entity | Semantic validation failed |
| 429 | Too many requests | Rate limit exceeded |
| 500 | Internal server error | Unexpected server error |
| 503 | Service unavailable | Graceful shutdown in progress |
| 504 | Gateway timeout | Downstream dependency timeout |

## Validation

- `name` is required, length 1-200 characters
- `description` is optional, length 0-2000 characters
- `metadata` is an optional object with arbitrary string keys and values
- `tags` is an optional array of strings, each length 1-100 characters
- `parent_id` is an optional UUID referencing an existing parent resource
- The `name` field must be unique within the parent's scope
- The `metadata` object size must not exceed 64 KiB

## Authorization

The endpoint requires bearer token authentication. The required scope is `metrics/write/billing`. The token is verified in a tower middleware. The middleware rejects tokens with an invalid signature, an expired expiration, or an insufficient scope. The middleware emits a 401 for invalid tokens and a 403 for insufficient scope. The token is a JWT with a `scope` claim. The token is signed with HS256.

## Rate limiting

The endpoint is rate-limited per caller. The default rate limit is `rate` requests per minute per caller. The caller is identified by the `X-Forwarded-For` header (if present) or by the source IP. The rate limiter is a token-bucket algorithm; the bucket is per-caller. The rate limiter is in-memory. A multi-instance deployment would need a shared rate limiter (e.g. Redis), which is not implemented at v1. The rate limiter emits a 429 response with a `Retry-After` header when the rate limit is exceeded.

## Idempotency

The endpoint accepts an `Idempotency-Key` header. The header value is a UUID. The server caches the response for 24 hours; a duplicate request with the same key returns the cached response. The cache is in-memory. The cache is per-endpoint. The cache is not shared across instances. The cache is lost on process restart. The cache key is the `Idempotency-Key` header value; the cache value is the response body and status code.

## Caching

The response is cached for `cache_ttl` seconds under the `cache_key`. The cache is invalidated on writes. The cache is in-memory. A multi-instance deployment would need a shared cache, which is not implemented at v1. The cache key is the request path + query parameters + relevant headers.

## Versioning

The endpoint is part of the v1 API. The version is in the path prefix `/api/v1/`. A breaking change requires a new v2 prefix. A non-breaking change (adding an endpoint, adding a field) is allowed in v1.

## Examples

```bash
# Example request
curl -X OPTIONS https://grapheon.tailnet/api/v1/blastradiusresults/abc-123 \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -H "Idempotency-Key: $(uuidgen)" \
  -d '{
    "name": "Updated name",
    "description": "Updated description"
  }'
```

```json
// Example response (200)
{
  "id": "abc-123",
  "name": "Updated name",
  "description": "Updated description",
  "status": "active",
  "updated_at": "2026-07-14T12:00:00Z",
  "version": 2
}
```

## Errors

Errors are returned as JSON objects with a `code`, a `message`, and a `remediation` field. The `code` is a stable string; the `message` is a human-readable string; the `remediation` is a human-readable suggestion. The `code` is also included in the `X-Error-Code` response header so the caller can read it without parsing the body.

## Body

The endpoint accepts the standard request body. The response body is documented above. The endpoint is part of the v1 API. The endpoint is documented in the OpenAPI spec at `/api/v1/openapi.json` and the Swagger UI at `/api/v1/docs`. The OpenAPI spec is generated from the Rust code using `utoipa` annotations. The spec is committed to the repository at `docs/api/openapi.json`. The spec is the source of truth for the API contract.

## See also

- `docs/adrs/` — architectural decisions
- `docs/journeys/` — user-flow walkthroughs
- `docs/runbooks/` — operational runbooks
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
