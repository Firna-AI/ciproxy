# Resume the paused GCP deployment

- **Severity:** Medium. **Effort:** Medium. **Confidence:** Medium.
  **Harder later:** No.
- **Kind:** Post-merge task.
- **Added:** 2026-12-01, from the branch
  `calummoore/shutdown-services-nmd5`.
- **Location:** `.github/workflows/deploy-main-preview.yml`,
  `.github/workflows/deploy-production.yml`, `deploy/terraform/shared/`,
  `deploy/terraform/data/`, `deploy/terraform/modules/edge/monitoring.tf`,
  `deploy/runtime-identity.md`, and `deploy/runtime.md`.
- **Reason:** The work on ciproxy is on hold, so the deployment in the GCP
  project `ciproxy` stays paused until the work starts again.

- **Terms:**
  - **Main preview** and **production:** the two environments in the GCP
    project `ciproxy`. `deploy/README.md` describes them.
  - **Control plane:** the hosted ciproxy service. Each environment runs
    it as the Kubernetes Deployment `control-plane` in the namespace
    `ciproxy-<env>`, on the shared GKE cluster `ciproxy-shared`.
  - **NEG:** a network endpoint group. GKE creates one in each zone for the
    control plane and for the release server. The backend services of the
    load balancers send traffic to them.
  - **Runtime UID:** the UID of the Kubernetes ServiceAccount
    `control-plane` of each namespace. The Google runtime account trusts
    only this UID. `deploy/runtime-identity.md` describes it.
- **Background:** On 2026-12-01 the user put the work on hold and asked to
  shut down the GCP services to save cost. The service was not live. The
  user approved the deletion of both databases. On 2026-12-02 the user
  chose to delete the cluster and the NAT too, and to keep the load
  balancers, so that the site stays up. The operator made these changes
  outside Terraform:
  - The GitHub workflows "Deploy main preview" and "Deploy production" are
    disabled. Without this, the next push to `main` would deploy again.
    `.github/workflows/deploy-staging.yml` is gone from the repository, so
    its "Deploy staging" entry cannot run.
  - The Cloud SQL instances `ciproxy-main-preview` and
    `ciproxy-production` are deleted, with their databases and automatic
    backups. No copy of the data exists. On 2026-12-02 the user chose a
    smaller production size for the restore: `db-custom-1-3840`, with 1
    dedicated vCPU, 3.75 GB, 100 connections, and high availability.
    `deploy/terraform/modules/foundation/data.tf` creates it at that size.
    It costs about $105 a month, against about $204 for the deleted
    `db-custom-2-7680`.
  - The GKE cluster `ciproxy-shared` is deleted, with its namespaces, its
    Helm releases, and its `control-plane` ServiceAccounts. So the runtime
    UIDs in the protected bootstrap state belong to accounts that no
    longer exist.
  - The router `ciproxy-shared` and its Cloud NAT are deleted.
  - The 16 NEGs of the old cluster are deleted. GKE had made them in the
    zones `us-central1-a`, `-b`, `-c`, and `-f`. They were first removed
    from the four backend services `ciproxy-<env>-control-plane` and
    `ciproxy-<env>-release`, which now have no backends. A new cluster
    cannot use a NEG that holds the UID of another cluster.
  - The uptime checks `ciproxy-<env>-api` and `ciproxy-<env>-releases`,
    and their alert policies, are deleted for both environments. On
    2026-12-02 the user also chose to keep main preview without uptime
    checks after a restore, so its `site`, `docs`, and `dashboard` checks
    and alert policies are deleted too. Each check runs each minute from
    three regions. Google charges $0.30 for each 1,000 runs above 1
    million runs a month in the project. The 5 production checks fit in
    that allowance. The 10 checks of both environments cost about $94 a
    month.
  - The load balancers, the static site and dashboard buckets, the image
    buckets, the DNS zones, the KMS keys, the secrets, the Artifact
    Registry repository, the network, and the Terraform state stay. The
    secrets keep their enabled versions. So `ciproxy.dev`, its docs, and
    the dashboard pages stay up. `/api`, `/agent`, `/hooks`, and
    `get.ciproxy.dev` return 503.
  - The launch handoff is complete. So only the production caller can
    write the shared root and the data and edge roots of both
    environments. A main preview run fails without a cluster, and then
    production does not run.
- **Task:** Do these steps in order. Run each command from the repository
  root, with the operator credentials of `deploy/identities.md` and
  application-default credentials. Read each saved plan before its apply.
  The steps follow "ServiceAccount recreation" and "First live token
  exchange" in `deploy/runtime-identity.md`, and "Prepare the database" in
  `deploy/runtime.md`.
  1. Wait at least seven days after 2026-12-01. Cloud SQL can refuse the
     name of a deleted instance for up to one week.
  2. In the GitHub environments `main-preview` and `production`, set
     `CONTROL_PLANE_RUNTIME_READY=false`. Set `PUBLIC_UPTIME_ENABLED=false`
     in `main-preview`, so that its checks stay off. Keep
     `PUBLIC_UPTIME_ENABLED=true` in `production`, and the repository
     variable `PRODUCTION_DEPLOY_ENABLED=true`. Check
     that the other deploy variables of `deploy/setup.md` are still set.
     With the runtime off, the first runs need no database.
  3. Recreate the cluster, the router, and the NAT. CI cannot do this,
     because the main preview run needs the cluster before production
     runs:

     ```sh
     python3 deploy/scripts/terraform.py plan production shared
     cat .context/plans/production/shared/plan.txt
     python3 deploy/scripts/terraform.py apply production shared
     gcloud container clusters describe ciproxy-shared --region=us-central1 \
       --project=ciproxy --format='yaml(name,location,autopilot.enabled,workloadIdentityConfig)'
     ```

     Confirm `ciproxy-shared`, `us-central1`, Autopilot enabled, and the
     pool `ciproxy.svc.id.goog`. The operator needs
     `roles/container.admin` for the next step.
  4. Create both namespaces and their `control-plane` ServiceAccounts on
     the new cluster. Use a new UID file, because the old UIDs are gone.
     Then record the new UIDs once, as `production`, because the launch
     handoff is complete:

     ```sh
     UID_FILE=.context/deploy/ciproxy/resume-runtime-uids.json
     python3 deploy/scripts/namespace_access.py main-preview --uid-file="$UID_FILE"
     python3 deploy/scripts/namespace_access.py production --uid-file="$UID_FILE"
     bash deploy/scripts/bootstrap.sh production --existing-state \
       --runtime-uids="$UID_FILE"
     terraform -chdir=deploy/terraform/bootstrap output -json runtime_service_account_uids
     ```

     Compare the output with the UID of each `control-plane`
     ServiceAccount.
  5. Save the shared plan and its approval for the replaced runtime
     bindings. The plan policy refuses the replacement without this exact
     file:

     ```sh
     python3 deploy/scripts/terraform.py plan production shared
     cat .context/plans/production/shared/plan.txt
     mkdir -p deploy/approvals/shared
     python3 deploy/scripts/terraform_policy.py approval production shared \
       .context/plans/production/shared/plan.json \
       --reason='Replace the operator-verified runtime ServiceAccount UID.' \
       > deploy/approvals/shared/shared.json
     ```

  6. Enable the workflows:

     ```sh
     gh workflow enable "Deploy main preview"
     gh workflow enable "Deploy production"
     ```

  7. Merge the approval file into `main` through a pull request. Merge a
     new commit even when nothing else changed. A disabled workflow made no
     run for the pushes of the pause, so no old run can be run again. The
     main preview run installs the release server and creates new NEGs.
     The production run then replaces the runtime bindings, creates both
     Cloud SQL instances, and promotes both edge roots. The edge roots
     attach the new NEGs and recreate the production `releases` uptime
     check.
  8. For each environment, run the token exchange probe of "First live
     token exchange" in `deploy/runtime-identity.md`. A failure blocks the
     runtime. Do not work around it with a name-based member.
  9. For each environment, do
     [Prepare the database](../../deploy/runtime.md#prepare-the-database).
     The control plane creates its tables at startup.
  10. Set `CONTROL_PLANE_RUNTIME_READY=true` in both GitHub environments.
      Remove `deploy/approvals/shared/shared.json` in a new pull request,
      because a consumed approval fails the next plan. Merge it. These runs
      start the control plane and recreate the production `api` uptime
      check.
  11. Delete the local UID file
      `.context/deploy/ciproxy/resume-runtime-uids.json`.
- **Impact if no action:** The dashboard API, the agent connection, and
  the CLI downloads at `get.ciproxy.dev` stay off. Each follow-up item that
  needs a live check on the main preview stays blocked.
- **Needs:** The operator credentials of `deploy/identities.md`, access to
  the GitHub environment variables, two merges into `main`, and seven days
  after the database deletion.
- **Done when:**
  - Both workflows are enabled, and no approval file stays in
    `deploy/approvals/shared/`.
  - The cluster, both Cloud SQL instances, and the NAT exist, and each
    `control-plane` Deployment is ready.
  - `https://br-main.preview.app.ciproxy.dev/api/health/ready`,
    `https://app.ciproxy.dev/api/health/ready`, and
    `https://get.ciproxy.dev/` return 200.
  - Production has the uptime checks `site`, `docs`, `dashboard`,
    `releases`, and `api`, with their alert policies. Main preview has no
    uptime checks.
