# Rollback & Disaster Recovery Guide

**Status:** Documented  
**Pillar:** C11 (Distribution/Deploy), L118 (Rollback plan)  
**Audit Score Prior:** 1/3 (△ Partial)  
**Target Score After:** 3/3 (✓ Excellent)

---

## Table of Contents

1. [Database Backup & Restore](#1-database-backup--restore)
2. [Helm Rollback (Kubernetes)](#2-helm-rollback-kubernetes)
3. [Docker Compose Rollback](#3-docker-compose-rollback)
4. [Version Compatibility Considerations](#4-version-compatibility-considerations)
5. [Data Loss Prevention](#5-data-loss-prevention)
6. [Recovery Testing Procedure](#6-recovery-testing-procedure)
7. [Emergency Contact & Escalation](#7-emergency-contact--escalation)

---

## 1. Database Backup & Restore

Grapheon supports **PostgreSQL** (production) and **SQLite** (development). This section covers both.

### 1.1 PostgreSQL — Automated Backup

Schedule via cron or Kubernetes CronJob:

```bash
#!/usr/bin/env bash
# backup-pg.sh — run daily via cron/CronJob
set -euo pipefail

BACKUP_DIR="${BACKUP_DIR:-/var/backups/tracera/postgres}"
RETENTION_DAYS="${RETENTION_DAYS:-30}"
TIMESTAMP="$(date +%Y%m%dT%H%M%SZ)"
DB_URL="${DATABASE_URL:-postgres://tracera:tracera@localhost:5432/tracera}"

mkdir -p "$BACKUP_DIR"

# Extract connection parts from DATABASE_URL
PG_HOST=$(echo "$DB_URL" | sed -n 's/.*@\(.*\):.*/\1/p')
PG_PORT=$(echo "$DB_URL" | sed -n 's/.*:\([0-9]*\)\/.*/\1/p')
PG_USER=$(echo "$DB_URL" | sed -n 's/.*\/\/\(.*\):.*/\1/p')
PG_DB=$(echo "$DB_URL" | sed -n 's/.*\/\([^?]*\).*/\1/p')

# Full backup (compressed)
pg_dump \
  -h "$PG_HOST" \
  -p "${PG_PORT:-5432}" \
  -U "$PG_USER" \
  -d "$PG_DB" \
  -F c \
  -f "${BACKUP_DIR}/tracera_${TIMESTAMP}.dump"

# Schema-only backup (for version compatibility checks)
pg_dump \
  -h "$PG_HOST" \
  -p "${PG_PORT:-5432}" \
  -U "$PG_USER" \
  -d "$PG_DB" \
  -s \
  -f "${BACKUP_DIR}/tracera_schema_${TIMESTAMP}.sql"

# Prune old backups
find "$BACKUP_DIR" -name "tracera_*.dump" -mtime +$RETENTION_DAYS -delete
find "$BACKUP_DIR" -name "tracera_schema_*.sql" -mtime +$RETENTION_DAYS -delete

# Log
echo "Backup complete: tracera_${TIMESTAMP}.dump (${RETENTION_DAYS}d retention)"
```

### 1.2 PostgreSQL — Point-in-Time Recovery (PITR)

Requires WAL archiving to be configured on the PostgreSQL instance:

```bash
# 1. Restore base backup
pg_restore -d tracera /var/backups/tracera/postgres/tracera_20260707T000000Z.dump

# 2. Create recovery.conf (or use pg_ctl promote on replica)
cat > /var/lib/postgresql/data/recovery.conf << EOF
restore_command = 'cp /var/lib/postgresql/archive/%f %p'
recovery_target_time = '2026-07-07 14:30:00 UTC'
recovery_target_action = 'promote'
EOF

# 3. Start PostgreSQL — it will replay WAL to the target time
pg_ctl start -D /var/lib/postgresql/data
```

### 1.3 PostgreSQL — Restore from Dump

```bash
# Restore to existing database (drops existing data)
pg_restore \
  -h localhost \
  -U tracertm \
  -d tracertm \
  --clean \
  --if-exists \
  /var/backups/tracera/postgres/tracera_20260707T000000Z.dump

# Restore to a new database (safe — no data loss on original)
createdb -U tracertm tracertm_restore_test
pg_restore \
  -h localhost \
  -U tracertm \
  -d tracertm_restore_test \
  /var/backups/tracera/postgres/tracera_20260707T000000Z.dump
```

### 1.4 SQLite — Backup & Restore

```bash
# Backup (Grapheon defaults to ~/.grapheon/data/grapheon.db or DATA_DIR)
sqlite3 /data/grapheon.db ".backup '/var/backups/tracera/sqlite/tracera_$(date +%Y%m%d).db'"

# Restore
sqlite3 /data/grapheon.db ".restore '/var/backups/tracera/sqlite/tracera_20260707.db'"
```

### 1.5 Encryption at Rest

For production backups, encrypt before off-site storage:

```bash
gpg --symmetric --cipher-algo AES256 \
  /var/backups/tracera/postgres/tracera_20260707T000000Z.dump

# Store key separately from backup data
```

---

## 2. Helm Rollback (Kubernetes)

### 2.1 Standard Rollback

```bash
# List releases
helm list -n tracera

# Rollback to previous revision
helm rollback tracera 0 -n tracera

# Rollback to a specific revision
helm rollback tracera <REVISION> -n tracera

# Check rollback status
helm status tracera -n tracera
```

### 2.2 Rollback with Wait and Timeout

```bash
# Rollback and wait for pods to become ready
helm rollback tracera 0 -n tracera \
  --wait \
  --timeout 5m \
  --atomic

# If rollback hangs, inspect:
kubectl get pods -n tracera
kubectl describe pod -n tracera <POD_NAME>
kubectl logs -n tracera <POD_NAME>
```

### 2.3 Manual Recovery (if Helm state is corrupt)

```bash
# 1. Apply previous manifest versions directly
kubectl apply -f deploy/kubernetes/templates/tracera.yaml --previous  # Not native kubectl; use version control

# Better: re-apply a known-good manifest from git
git checkout <PREVIOUS_STABLE_TAG> -- deploy/kubernetes/
kubectl apply -f deploy/kubernetes/templates/

# 2. Restore database from backup (see §1)

# 3. Verify probes
kubectl get events -n tracera --sort-by='.lastTimestamp'
kubectl port-forward -n tracera pod/<POD> 8080:8080
curl http://localhost:8080/health
```

### 2.4 ConfigMap / Secret Rollback

Helm does NOT automatically roll back ConfigMaps and Secrets to previous
revisions. Apply them manually if a rollback requires reverting config:

```bash
# Find the previous revision's config
helm get values tracera --revision <PREV_REV> -n tracera > prev-values.yaml

# Re-apply
helm upgrade tracera deploy/kubernetes/ \
  -f prev-values.yaml \
  -n tracera \
  --wait
```

---

## 3. Docker Compose Rollback

### 3.1 Source Version Rollback

The self-hosted Compose file carries no application image tag to revert:
`tracera-server` runs `cargo run --release -p tracera-server` from the repository mounted at
`/workspace`, and the only images are the pinned upstream bases `rust:1.82-bookworm` and
`caddy:2.8-alpine`. There is no `GRAPHEON_IMAGE_TAG`. Version selection is done by checking out
the previous git revision in the workspace the stack mounts:

```bash
# Stop current stack
docker compose -f deploy/selfhost/docker-compose.selfhost.yml down

# Select the previous release in the mounted workspace (repo root is ../.. from deploy/selfhost)
git -C ../.. checkout v0.1.0

# Rebuild and restart against that source
docker compose -f deploy/selfhost/docker-compose.selfhost.yml up -d --build
```

### 3.2 Full Clean Restart

```bash
# Full teardown (preserves volumes)
docker compose -f deploy/selfhost/docker-compose.selfhost.yml down

# Remove only the app container, keep volumes
docker compose -f deploy/selfhost/docker-compose.selfhost.yml rm -f tracera-server

# Select the previous release in the mounted workspace, then restart against it
git -C ../.. checkout v0.1.0
docker compose -f deploy/selfhost/docker-compose.selfhost.yml up -d --build
```

### 3.3 Production Docker Compose Rollback (docker-compose.yml)

```bash
# Stop the server (preserves Postgres data volume)
docker compose stop grapheon-server

# Revert image tag
docker compose -f docker-compose.yml up -d grapheon-server

# If DB migration needs rollback too (see §1 + §4):
docker compose exec postgres pg_dump -U tracera tracera > /tmp/pre_rollback_dump.sql
# Run Alembic downgrade
docker compose exec grapheon-server alembic downgrade -1
```

---

## 4. Version Compatibility Considerations

### 4.1 Database Migration Ordering

Grapheon uses **Alembic** (Python backend) and **sqlx** (Rust server) for
database migrations.

| Component                     | Migration Tool                   | Forward                           | Rollback                      |
| ----------------------------- | -------------------------------- | --------------------------------- | ----------------------------- |
| Python SDK / backend          | Alembic (`alembic upgrade head`) | `alembic upgrade +1`              | `alembic downgrade -1`        |
| Rust server (grapheon-server) | sqlx (compile-time checked)      | Rebuild with newer sqlx-data.json | Rebuild with previous version |

**Critical rule:** Database backrev must always precede code backrev. The
rollback sequence is:

```
1. Run Alembic downgrade  ← database backrev first
2. Deploy previous code   ← then code rollback
```

If code rolls back before the database, the old code will fail against the
newer schema. Use the **expand-contract pattern** for zero-downtime:

- **Expand phase:** Add new columns/tables (old code ignores them).
- **Migrate phase:** Backfill and switch reads.
- **Contract phase:** Remove old columns (after old code is retired).

Per-migration upgrade/downgrade commands are documented in
[`docs/04-guides/DEPLOYMENT_GUIDE.md`](../04-guides/DEPLOYMENT_GUIDE.md) (§Database Migrations,
`alembic upgrade head` / `alembic downgrade -1`). Note that `alembic/` currently ships only
`env.py` with no `versions/` directory, so no per-migration downgrade script exists in this tree:
a migration that must be reversible needs a `downgrade()` added before it is applied.

### 4.2 API Compatibility

| Component        | Backwards Compat                  | Notes                                      |
| ---------------- | --------------------------------- | ------------------------------------------ |
| Rust API (axum)  | ✅ Strict — all changes additive  | New endpoints don't break old clients      |
| Python SDK       | ✅ Strict — version-pinned client | Client negotiates API version via header   |
| Electron desktop | ~ Best-effort                     | Desktop auto-update checks compatibility   |
| CLI              | ✅ Strict                         | CLI pins API version                       |
| MCP server       | ❌ Breaking changes possible      | MCP tools are versioned; check `--version` |

### 4.3 State / Data Format

- **SQLite databases** from newer versions may not open correctly on older binaries.
  Always test schema compatibility before rollback.
- **Cache files** (`DATA_DIR/cache/`) can be safely deleted on rollback — they
  will regenerate.
- **Session tokens** issued by a newer version may not be accepted by an older
  version. Expect all sessions to be invalidated on rollback.

### 4.4 Multi-Component Rollback Order

```
┌─────────────────────────────────────────────────────┐
│ 1. Database migration downgrade                     │
│    (alembic downgrade -N)                           │
├─────────────────────────────────────────────────────┤
│ 2. Rust server rollback                             │
│    (helm rollback OR docker compose with old tag)   │
├─────────────────────────────────────────────────────┤
│ 3. Python backend rollback                          │
│    (if deployed separately)                         │
├─────────────────────────────────────────────────────┤
│ 4. Frontend / desktop rollback                      │
│    (Electron auto-update channel revert)            │
├─────────────────────────────────────────────────────┤
│ 5. Verify health endpoints                          │
│    /health, /ready, /api/v1/evidence/health         │
└─────────────────────────────────────────────────────┘
```

---

## 5. Data Loss Prevention

### 5.1 Backup Verification Checklist

Verify every backup immediately after creation:

- [ ] File exists and has non-zero size
- [ ] `pg_restore --list` returns expected schema objects (PostgreSQL)
- [ ] Dump is not corrupted: `gpg --verify` if signed
- [ ] Can be restored to a clean database in a test environment
- [ ] Retention policy is respected (old backups pruned)

### 5.2 Backup Redundancy

| Tier     | Storage                         | Frequency          | Retention |
| -------- | ------------------------------- | ------------------ | --------- |
| Local    | Docker volume / host filesystem | Daily              | 7 days    |
| Off-site | S3-compatible object store      | After local backup | 30 days   |
| Cold     | Glacier / Deep Archive          | Weekly             | 1 year    |

### 5.3 Pre-Deployment Safety Checks

Before any production deploy:

- [ ] Database backup completed and verified within last 24 hours
- [ ] Schema diff reviewed (`alembic upgrade --sql head` to preview SQL)
- [ ] `helm template` output reviewed (no unexpected resource changes)
- [ ] Rollback plan documented in the deployment PR/issue
- [ ] At least one other team member has reviewed the change
- [ ] Feature flag or canary deployment available for risky changes

### 5.4 Disaster Recovery Objectives

| Metric                         | Target       | Measurement                           |
| ------------------------------ | ------------ | ------------------------------------- |
| Recovery Point Objective (RPO) | ≤ 1 hour     | Max data loss from last backup        |
| Recovery Time Objective (RTO)  | ≤ 30 minutes | Time from incident to serving traffic |
| Backup Verification            | 100%         | Every backup tested before reliance   |

---

## 6. Recovery Testing Procedure

Run this procedure **quarterly** (or after any infrastructure change) to verify
that rollback processes work end-to-end.

### 6.1 Scheduled Recovery Drill

```bash
# 1. Provision an isolated test environment
kubectl create ns tracera-drill

# 2. Deploy a known version
helm install tracera-test deploy/kubernetes/ \
  --set image.tag=v0.1.0 \
  -n tracera-drill

# 3. Generate test data
curl -X POST http://localhost:8080/api/v1/evidence \
  -H "Content-Type: application/json" \
  -d '{"id": "drill-001", "description": "Recovery drill test data"}'

# 4. Create a backup
pg_dump -U tracera -d tracera -F c -f /tmp/drill_backup.dump

# 5. Simulate upgrade (apply a breaking migration if one exists,
#    otherwise use a known non-breaking schema change)
helm upgrade tracera-test deploy/kubernetes/ \
  --set image.tag=v0.2.0 \
  -n tracera-drill

# 6. Execute rollback per this guide
helm rollback tracera-test 0 -n tracera-drill --wait --timeout 5m

# 7. Restore database
pg_restore --clean --if-exists -U tracera -d tracera /tmp/drill_backup.dump

# 8. Verify data integrity
curl http://localhost:8080/api/v1/evidence/drill-001
# Expected: {"id": "drill-001", "description": "Recovery drill test data", ...}

# 9. Clean up drill namespace
kubectl delete ns tracera-drill
```

### 6.2 Recovery Drill Checklist

- [ ] Test environment provisioned
- [ ] Database backup taken and verified
- [ ] Helm rollback completed without errors
- [ ] Database restore completed without errors
- [ ] All health endpoints return 200
- [ ] Test data is present and correct
- [ ] Rollback did not cause cascading failures in dependent services
- [ ] Rollback completed within RTO (≤ 30 min)
- [ ] Drill results documented in `docs/ops/recovery-drills/`

### 6.3 Measuring Recovery Time

```bash
# Time each phase during a drill
START_TIME=$(date +%s)

# Phase 1: Database backrev (if needed)
# ... run alembic downgrade ...
PHASE1_END=$(date +%s)
echo "Phase 1 (database): $((PHASE1_END - START_TIME))s"

# Phase 2: Helm rollback
helm rollback tracera 0 -n tracera --wait --timeout 5m
PHASE2_END=$(date +%s)
echo "Phase 2 (helm): $((PHASE2_END - PHASE1_END))s"

# Phase 3: Health verification
for i in $(seq 1 12); do
  if curl -sf http://localhost:8080/health > /dev/null 2>&1; then
    echo "Health check passed after ${i}s"
    break
  fi
  sleep 5
done
PHASE3_END=$(date +%s)
echo "Phase 3 (verification): $((PHASE3_END - PHASE2_END))s"

echo "Total RTO: $((PHASE3_END - START_TIME))s"
```

---

## 7. Emergency Contact & Escalation

| Role             | Contact                                                 | Escalation Time |
| ---------------- | ------------------------------------------------------- | --------------- |
| On-call engineer | [Slack #tracera-ops](https://pheno-studio.slack.com)    | Immediate       |
| Database admin   | [pg-alerts@pheno.studio](mailto:pg-alerts@pheno.studio) | 15 min          |
| Security team    | [security@pheno.studio](mailto:security@pheno.studio)   | 1 hour          |
| Engineering lead | [eng-lead@pheno.studio](mailto:eng-lead@pheno.studio)   | 1 hour          |

### Incident reporting

All rollbacks and disaster recovery events should be logged to the
[incident postmortem process](../remediation/OBSERVABILITY.md) within 24
hours of resolution.

---

## Quick Reference Card

| Scenario                   | Action                                                                                                                                                  | Time      |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | --------- |
| Bad deploy (still running) | `helm rollback tracera 0 -n tracera`                                                                                                                    | 2-5 min   |
| Bad deploy (crashed)       | `kubectl -n tracera rollout undo deployment/$(kubectl -n tracera get deploy -l app.kubernetes.io/name=tracera -o jsonpath='{.items[0].metadata.name}')` | 1-3 min   |
| Bad DB migration           | `alembic downgrade -1` then rollback code                                                                                                               | 5-10 min  |
| Data corruption            | Restore from backup (see §1.2 / §1.3)                                                                                                                   | 10-30 min |
| Full cluster failure       | Re-deploy from Helm + restore from off-site backup                                                                                                      | 30-60 min |
| Accidental deletion        | PITR to timestamp before deletion (see §1.2)                                                                                                            | 15-45 min |

---

**Last reviewed:** 2026-07-07  
**Next drill:** Q3 2026  
**Owner:** Grapheon infrastructure team
