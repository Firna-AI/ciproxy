# Resume the paused GCP deployment

- **Severity:** Medium. **Effort:** Small. **Confidence:** High.
  **Harder later:** No.
- **Kind:** Post-merge task.
- **Added:** 2026-12-01, from the branch
  `calummoore/shutdown-services-nmd5`.
- **Location:** `.github/workflows/deploy-main-preview.yml`,
  `.github/workflows/deploy-production.yml`,
  `deploy/terraform/modules/foundation/data.tf`,
  `deploy/terraform/modules/edge/monitoring.tf`, and `deploy/runtime.md`.
- **Reason:** The work on ciproxy is on hold, so the deployment in the GCP
  project `ciproxy` stays paused until the work starts again.

- **Terms:**
  - **Main preview** and **production:** the two environments in the GCP
    project `ciproxy`. `deploy/README.md` describes them.
  - **Control plane:** the hosted ciproxy service. Each environment runs
    it as the Kubernetes Deployment `control-plane` in the namespace
    `ciproxy-<env>`, on the shared GKE cluster `ciproxy-shared`.
  - **Data root:** the Terraform root `deploy/terraform/data`. It owns the
    Cloud SQL instance, its database, and its IAM user for each
    environment.
- **Background:** On 2026-12-01 the user put the work on hold and asked to
  shut down the GCP services to save cost. The service was not live, and
  the user approved the deletion of both databases. The operator made
  these changes outside Terraform:
  - The GitHub workflows "Deploy main preview" and "Deploy production" are
    disabled. Without this, the next push to `main` would recreate the
    databases. `.github/workflows/deploy-staging.yml` is gone from the
    repository, so its "Deploy staging" entry cannot run.
  - The `control-plane` Deployment of both namespaces has zero replicas.
    So `/api`, `/agent`, and `/hooks` of each dashboard host fail.
  - The Cloud SQL instances `ciproxy-main-preview` and
    `ciproxy-production` are deleted, with their databases and automatic
    backups. No copy of the data exists.
  - The uptime checks `ciproxy-<env>-api` and their alert policies
    `ciproxy-<env>-api-unavailable` are deleted for both environments.
- **Task:** Do these steps in order. Run each command from the repository
  root, with the operator credentials of `deploy/identities.md`.
  1. Wait at least seven days after 2026-12-01. Cloud SQL can refuse the
     name of a deleted instance for up to one week.
  2. Enable the workflows:

     ```sh
     gh workflow enable "Deploy main preview"
     gh workflow enable "Deploy production"
     ```

  3. Push to `main`, or run "Deploy main preview" again on the last `main`
     commit. The data root plans the creation of the instance, the
     database, and the IAM user. The edge root plans the creation of the
     two uptime checks and their alert policies. These creates need no
     approval file. The workload rollout then fails, because the database
     user has no rights yet.
  4. For each environment, do
     [Prepare the database](../../deploy/runtime.md#prepare-the-database).
     The control plane creates its tables at startup.
  5. Run the failed deploy again. Helm sets the replicas of
     `control-plane` back to the chart value.
- **Impact if no action:** The dashboard API and the agent connection stay
  off. Each follow-up item that needs a live check on the main preview
  stays blocked.
- **Needs:** The operator credentials, and seven days after the deletion.
- **Done when:**
  - Both workflows are enabled.
  - Both Cloud SQL instances exist and each `control-plane` Deployment is
    ready.
  - `https://br-main.preview.app.ciproxy.dev/api/health/ready` and
    `https://app.ciproxy.dev/api/health/ready` return 200.
  - The uptime checks `ciproxy-<env>-api` and their alert policies exist
    again.
