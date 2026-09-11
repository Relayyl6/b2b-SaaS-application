# Production Infrastructure

This folder contains the configurations necessary to take the B2B SaaS E-Commerce platform to production, solving local DB migration collisions and ensuring high availability.

## 1. The Universal Dockerfile (`/Dockerfile`)
Located in the root of the `rust-backend`, this multi-stage Dockerfile uses `cargo-chef`. 
* **Why cargo-chef?** Rust compilation is incredibly slow. `cargo-chef` caches your dependency tree so that building a new image only recompiles your business logic (taking seconds instead of minutes).
* **How it works:** It takes a `SERVICE_NAME` build argument so you don't need 15 different Dockerfiles. It builds exactly the microservice you want.

## 2. Docker Compose (Local Prod Simulation)
Located in `infrastructure/docker/docker-compose.yml`.
* **The Fix:** It mounts `init-dbs.sql` into the Postgres container on startup. This automatically creates `commerce_orders`, `commerce_inventory`, etc.
* **Result:** Every microservice now has its own isolated database, meaning `sqlx::migrate!` will never crash with a `VersionMissing` error again!
* **To run:** 
  ```bash
  cd infrastructure/docker
  docker-compose up --build
  ```

## 3. Kubernetes Manifests (`infrastructure/k8s/`)
When deploying to AWS (EKS) or GCP (GKE), you will use Kubernetes manifests.
* **`api-gateway.yaml`**: An example of how to deploy the gateway. It scales the gateway to 3 replicas for high availability and attaches it to an external LoadBalancer to receive internet traffic on port 80.
* **Secrets Management**: Notice it pulls the `DATABASE_URL` and `REDIS_URL` from a Kubernetes Secret (`db-credentials`) rather than hardcoding them, keeping your production environment secure.
