# Staging Deploy (M7)

## Prerequisites

- Container registry access for `bhishma/platform`, `bhishma/gateway`, `bhishma/web`
- Kubernetes cluster + Ingress controller (nginx example)
- Managed Postgres (or in-cluster) reachable via `DATABASE_URL`

## Build images

```bash
docker build -f deploy/docker/Dockerfile.platform -t bhishma/platform:staging .
docker build -f deploy/docker/Dockerfile.gateway -t bhishma/gateway:staging .
docker build -f deploy/docker/Dockerfile.web -t bhishma/web:staging .
# push to your registry and retag manifests accordingly
```

## Apply manifests

```bash
kubectl apply -f deploy/k8s/namespace.yaml
cp deploy/k8s/secret.example.yaml /tmp/bhishma-secret.yaml
# edit DATABASE_URL + BHISHMA_JWT_SECRET
kubectl apply -f /tmp/bhishma-secret.yaml
kubectl apply -f deploy/k8s/configmap.yaml
kubectl apply -f deploy/k8s/platform.yaml
kubectl apply -f deploy/k8s/gateway.yaml
kubectl apply -f deploy/k8s/web.yaml
kubectl apply -f deploy/k8s/ingress.yaml
```

## Verify

```bash
kubectl -n bhishma rollout status deploy/bhishma-platform
kubectl -n bhishma rollout status deploy/bhishma-gateway
curl -sf https://staging.bhishma.local/healthz
```

## Notes

- Platform runs SQL migrations on boot (`sqlx::migrate!`).
- Object store defaults to local disk unless `BHISHMA_S3_*` is set.
- Optional AI worker: Compose profile `ai` or a separate Deployment pointing `BHISHMA_AI_WORKER_URL`.
- Do not commit real secrets; use sealed-secrets / external-secrets in real staging.
