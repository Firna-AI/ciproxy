# Labels from queued jobs

Status: Active. On branch
`calummoore/github-actions-workflow-commit-main-ga4d`, no pull request yet.
The pull request that completes the work deletes this plan, as the `plans`
skill says.

A job uses ciproxy when its `runs-on` names a ciproxy label. GitHub sends
each scale set only the jobs of its own label name. So a job whose label
the workspace lacks, such as a typo or a new name, never reaches ciproxy.
The job waits silently, and GitHub cancels it after 24 hours. This change
lets ciproxy see such jobs through the GitHub `workflow_job` webhook. When
a missing label starts with `ciproxy`, ciproxy creates it from a template
label that a prefix rule picks. When ciproxy cannot create it, the
dashboard warns. ciproxy ignores every label that does not start with
`ciproxy`, because other runners serve those labels. The change adds no
GitHub App permission. It does not read workflow files, and it does not
re-run or cancel jobs.

Contract owners:

- [Labels](../docs/protocol/labels.md).
- [Security](../docs/protocol/security.md), "GitHub App permissions".
- The [`ciproxy-github` README](../crates/ciproxy-github/README.md).

## Decisions

User decisions, 23 November 2026, from a brainstorm in this workspace.
The brainstorm notes are under `.context/unknown-label-detection/`.

- **1. How ciproxy detects a job that waits for a label that no runner
  serves.** Chosen: **A**, the `workflow_job` webhook. The App already has
  "Actions", read, which allows this event, and the App already takes
  webhooks. Rejected: **B**, "Contents", read, and the `push` webhook,
  because it lets the App read all source code, every install must accept
  a new permission, and a static check cannot resolve `runs-on` values such
  as `${{ matrix.os }}`. Rejected: **C**, a customer-side lint, because it
  works only when the customer adds it. Left out: polling the REST API,
  because it gives the same data later and costs rate limit.
- **2. Whether ciproxy creates a missing `ciproxy` label.** Chosen: **A**,
  auto-create, on by default, with a dashboard notice. Rejected: **B**,
  off by default, because most customers never find the setting. Rejected:
  **C**, a one-click "Create label" button only, because the workflow then
  is not the only setup step. Accepted risk: a typo becomes a real label,
  and any person with push access to an allowed repository can add labels.
- **3. Where the template lives.** Chosen: **A**, the template is an
  existing label, and a new label copies its platform and size. Rejected:
  **B**, a separate form with its own size, because it duplicates the label
  dialog. Rejected: **C**, always copy `ciproxy`, because the customer
  cannot choose.
- **4. Names for macOS.** Chosen: **A**, more than one template, with the
  user's change: the customer controls the prefixes in Settings, for
  example "`ciproxy-macos-` uses `ciproxy-macos`". Rejected: **B**, always
  the template platform, because a macOS job then gets a Linux VM and
  fails. Rejected: **C**, no auto-create for `macos` names, because the
  user wants these names to work too.
- **5. Whether auto-create brings back a deleted label.** Chosen: **A**,
  yes, because the workflow still asks for it. Rejected: **B**, a warning
  only.

User decisions, 2 December 2026, on the open decisions of this plan. An
options check reviewed them first. Its report is under
`.context/labels-from-queued-jobs/`.

- **6. A prefix rule whose template label is deleted.** Chosen: **E**. The
  rule keeps its link to the deleted label. ciproxy uses an active label
  of the same name when one exists. Otherwise it copies the platform and
  size of the deleted row, which a delete keeps. The rule list marks the
  template as deleted. Rejected: **A**, "No template" and a warning only,
  because the rule then stops working. Rejected: **B**, move the rule to
  `ciproxy`, because macOS names then get Linux labels. Rejected: **C**, a
  delete dialog that asks for new templates, because it adds a step and
  can stop a deleted template from coming back. Rejected: **D**, a copy of
  the size in each rule, because the deleted row already keeps it.
  Rejected: **F**, refuse the delete, because it adds a refusal.
- **7. A limit on automatic labels.** Chosen: **F**. ciproxy deletes an
  automatic label that gets no job for 30 days. Decision 5A brings it back
  when a job asks for it again. Accepted cost: a periodic sweep, and the
  loss of the size edits of a deleted label. Rejected: **A**, no limit.
  Rejected: **B**, 10 labels a day, **C**, 25 labels in total, and **D**, 25
  labels for automatic creation only, because each adds a rejection.
  Rejected: **E**, a "Create label" button past a limit, because it needs a
  limit first.
- **8. Jobs that wait before their label exists.** Chosen: the
  recommendation. The spike in Milestone 3 runs first. If GitHub gives a
  waiting job to a new scale set, ciproxy needs nothing more. Otherwise
  **E**, a runner registration without a VM, when it wakes the job, or
  else **B**, one runner on each new scale set. Rejected: **A**, a notice
  only, because the first run of each new label then fails. Rejected:
  **C**, "Actions", write, and a re-run, because it asks every install for
  a write permission and cancels the other jobs of the run. Kept for later:
  **D**, start runners from the job counts of GitHub, if the spike shows
  that the counts include a waiting job.

### Design calls

My calls, 23 November 2026:

- **Switch.** Settings, under Labels, has a switch "Create labels from
  jobs". It is on in each workspace. When it is off, a matching job gets
  the warning only. Reason: "on by default" in Decision 2A needs a way to
  turn it off.
- **Prefix rules.** Settings, under Labels, gets a "New labels" list. Each
  rule has a prefix and a template label. The longest matching prefix
  wins. Every prefix starts with `ciproxy`. A workspace starts with two
  rules: `ciproxy` uses `ciproxy`, and `ciproxy-macos` uses
  `ciproxy-macos`. The `ciproxy` rule cannot be removed. Reason: this joins
  Decision 3A and Decision 4A. The template stays a label, and the
  `ciproxy` rule is the "use for new labels" choice of Decision 3A.
- **Name match.** ciproxy compares label names without case, as GitHub
  does. The unique index of active label names then uses the lower-case
  name. Reason: GitHub matches `runs-on` labels without case, and
  `ciproxy-Foo` and `ciproxy-foo` must give one label. Today the index
  `labels_active_workspace_name` is case-sensitive.
- **One label for each job.** ciproxy acts only on a job whose `runs-on`
  has exactly one label. A job with more labels gets the warning, with the
  reason that a ciproxy job names one label. Reason: each ciproxy scale set
  has one label, so GitHub never gives such a job to a ciproxy runner.
- **Events.** ciproxy acts only on the `queued` action of `workflow_job`.
  It ignores `in_progress` and `completed`. It ignores a job whose label
  the workspace already has. Reason: only a queued job can wait for a
  label.
- **Template values.** A new label copies every value of its template:
  the platform, the size, "Your machines", "Boat", and "When nothing
  fits". Reason: the template then fully describes the new label. A
  deleted template has both switches off, so a label from a deleted
  template gets the switches of a new label of its platform in the
  dashboard: Linux allows both, and macOS allows own machines only.
- **Last job.** The last job time of a label is the time of its newest job
  that ciproxy saved from GitHub. A label with no job counts from its
  creation time. Reason: ciproxy already saves each job of its labels, so
  Decision 7F needs no extra webhook writes.
- **Removal sweep.** A control plane worker runs once an hour. It deletes
  each automatic label whose last job is more than 30 days old, through
  the same delete as the dashboard. A label that the customer edited stays
  automatic. Reason: Decision 7F accepts the loss of size edits.
- **Removal notice.** The label list shows the removal date of each
  automatic label. Reason: the customer then sees why a label goes.
- **The macOS rule stays.** The customer can change the template of the
  `ciproxy-macos` rule, but cannot remove the rule. Reason: without it,
  macOS names fall to the `ciproxy` rule and get a Linux label, which
  Decision 4 rejected.
- **Repository access.** Only jobs of the repositories that the workspace
  allows can create a label or a warning. Public repositories never count.
  Reason: [Repository access](../docs/protocol/security.md#repository-access)
  already states this for jobs.
- **Name check.** An automatic label gets the same GitHub name check as a
  label from the dashboard. When GitHub refuses the name, ciproxy shows the
  warning and creates no label. Reason: the labels doc lets GitHub decide
  each name.
- **One label for many jobs.** Jobs that queue at the same time with the
  same missing name create one label. Reason: a label name is unique in a
  workspace.
- **Notice.** The dashboard tells the workspace about each automatic label:
  its name, its template, and the repository and workflow of the job. The
  mockup milestone sets the place and the words.
- **One create path.** The dashboard and the webhook create a label
  through one function: the GitHub name check, the store write, and the
  scale set reconcile. Before Milestone 5, this flow lived in the API
  handler `crates/ciproxy-api/src/handlers/labels.rs`, `create`. Reason:
  both paths then keep the same checks. Calls of the Milestone 5
  workspace, 2 December 2026, add these details:
  - **One trait method.** `GitHubApp::create_label` on `AppService` runs
    the three steps and stops at the first failure. Reason: the webhook
    lives in `ciproxy-github`, and the API already holds
    `Arc<dyn GitHubApp>`.
  - **A typed error for each step.** `CreateLabelError` has `Refused`,
    `Unchecked`, `NotSaved`, and `Unreconciled`. Reason: the API maps each
    step to its own status code, and the webhook needs the same split. One
    new variant on the shared `Error` type loses the step. Then a
    workspace with no active organization gets 409 instead of 503.
  - **The store error stays unchanged.** `InstallationStore::create_label`
    returns the store error. Reason: a taken name still gives 409, and the
    webhook can tell a taken name from other failures.
  - **`prepare_label` leaves the trait.** Reason: after the move no product
    code calls it, and a public check-only entry invites a second create
    path.
- **Origin.** A label row records where it came from: the dashboard, or a
  job with its repository and workflow name. Reason: the notice and the
  label list show it.
- **Missing labels.** ciproxy records each `ciproxy` name that it could
  not create, with the reason, the repository, the workflow, the last time
  that it saw the name, and a count. A Jobs notice shows each record. The
  notice ends 24 hours after the last job of the record. When the switch is
  off or GitHub refused the name, the notice also ends when the label
  exists. When the job names a `ciproxy` label beside other labels, the
  notice ends only after the 24 hours, also when the label exists. Reason:
  GitHub cancels the job after 24 hours, and GitHub never gives a job with
  more than one label to a ciproxy runner.
- **Lost deliveries.** The `workflow_job` event joins the event list of
  the webhook recovery in `crates/ciproxy-github/src/redelivery.rs`.
  Recovery skips a `workflow_job` delivery older than 24 hours. Reason: a
  lost delivery otherwise leaves the job waiting, and GitHub cancels the
  job after 24 hours. The recovery pass reads the whole delivery history,
  and `workflow_job` adds about three deliveries for each job. Milestone 6
  checks that the pass stays inside the GitHub rate limit.
- **No new permission.** The App subscribes to the `workflow_job` event in
  its GitHub settings. "Actions", read, already allows it, so existing
  installs accept nothing new. Reason: GitHub ties the event to that
  permission.

My calls, 2 December 2026, from the mockups of Milestone 1. A read-only
options check found that the decisions and the calls above settle each one:

- **Place and words.** The Labels tab ends with a "New labels" panel: the
  switch, then the rules in prefix order. A whole rule row opens its
  dialog. Jobs shows the notices above the live queue. The mockups give the
  words. Reason: the design call "Notice" leaves the place and the words to
  the mockups.
- **Starting rules keep their prefix.** The dialog of `ciproxy` and of
  `ciproxy-macos` shows the prefix with a lock and has no remove action. A
  rule that an Admin added can change its prefix and can be removed.
  Reason: a new prefix would remove a starting rule.
- **Prefix check.** The rule dialog refuses a prefix that does not start
  with `ciproxy`, and offers the prefix with `ciproxy-` in front. Reason:
  the design call "Prefix rules" says that every prefix starts with
  `ciproxy`.
- **Deleted template in the rules.** The rule list marks a deleted template
  "Deleted" and says "New labels get" with its saved platform and size. The
  picker keeps the deleted label as the current choice. Reason: Decision
  6E.
- **Template of a label from a job.** The origin of a label from a job also
  keeps its template: the name, the platform, and the size of the template
  as ciproxy copied them at creation. The notice of the new label shows
  these copied values, not the current size of the template. Reason: the
  notice names the template and its size, and the rules and the template
  can change later. The first review of pull request #152 added the copied
  values.
- **Origin and removal day.** The label list and the edit dialog of a label
  from a job name the workflow and the repository of its job, and its
  removal day, as "Removed on 18 December unless a job uses it". The dialog
  also says that a label that comes back copies its template again,
  without the edits. Reason: the design call "Removal notice", and an Admin
  learns before an edit that the edit goes with the label.
- **Templates from jobs.** The template picker offers every label of the
  workspace, also a label from a job. Reason: Decision 3A makes every label
  a possible template, and Decision 6E covers such a template after its
  removal.
- **Rules while the switch is off.** The rules stay, and an Admin can change
  them. Reason: the switch stops only the creation of labels.
- **Notices.** A new label gets an info notice with its name, its template
  with the platform and the size, the workflow and the repository of its
  job, and the time. A missing name gets a warning with the count of its
  jobs, the reason, the workflow and the repository, and the time of its
  newest job. A refused name and a job with more labels get no action,
  because the fix is in the workflow. Everyone but an Admin reads "Ask an
  Admin" in place of an action. Reason: the other notices of the Jobs page
  work this way.
- **No count in the figures.** The jobs of a missing name count in no figure
  of the Jobs page. Reason: ciproxy cannot see whether they still wait.
- **Refusal text.** The notice of a name that GitHub refused shows the
  refusal of GitHub, so the missing-label record keeps that text. Reason:
  the design call "Name check" gives both ways one check, and the label
  dialog shows the refusal of GitHub, as
  [Custom labels](../docs/protocol/labels.md#custom-labels) says.
- **Labels beside other labels.** A job that names a `ciproxy` label beside
  other labels gets the warning also when the workspace has that label.
  The design call "Missing labels" says when that warning ends. The design
  call "Events" ignores only a job whose one label exists. Reason: GitHub
  never gives such a job to a ciproxy runner, as the design call "One label
  for each job" says.
- **One wake for every new label.** The way to wake a waiting job that
  Milestone 9 builds lives in the one create path, so it also serves a
  label that an Admin adds. Reason: Decision 8 covers each job that waits
  before its label exists, and the design call "One create path" gives
  both ways one function.

## Milestone 1: Mockups

Tags: mockup

Depends on: none

The Settings Labels tab gets the switch and the prefix rules. The label
list shows automatic labels. The Jobs page gets the notices for automatic
and missing labels. Each screen has a mobile and a web variant.

- [x] Add the "New labels" section to
      `docs/mockups/src/screens/settings/labels.tsx`: the switch "Create
      labels from jobs" and the list of prefix rules.
      Branch: `calummoore/labels-from-jobs-m1-mockups-cdlo`.
- [x] Add a dialog screen that adds or edits a prefix rule: the prefix and
      the template label. Show the state where the prefix does not start
      with `ciproxy`.
      Branch: `calummoore/labels-from-jobs-m1-mockups-cdlo`.
- [x] Mark an automatic label in
      `docs/mockups/src/screens/settings/label-list.tsx` with its
      repository and workflow.
      Branch: `calummoore/labels-from-jobs-m1-mockups-cdlo`.
- [x] Show a rule whose template label is deleted, as Decision 6E says:
      the rule list marks the template as deleted and shows the size that
      new labels get.
      Branch: `calummoore/labels-from-jobs-m1-mockups-cdlo`.
- [x] Show the removal date of an automatic label in the label list, as
      Decision 7F and the design call "Removal notice" say.
      Branch: `calummoore/labels-from-jobs-m1-mockups-cdlo`.
- [x] Add the Jobs notices: a new automatic label, and a missing label for
      each reason. The reasons are the switch is off, GitHub refused the
      name, and the job names more than one label.
      Branch: `calummoore/labels-from-jobs-m1-mockups-cdlo`.
- [x] Add the Mokly entries under
      `docs/mockups/src/entries/app/settings/` and
      `docs/mockups/src/entries/app/jobs/`. Keep each page at five screens
      or fewer.
      Branch: `calummoore/labels-from-jobs-m1-mockups-cdlo`.
- [x] Run `npm --prefix ts run mockups:check`. Smoke-test the changed
      pages.
      Branch: `calummoore/labels-from-jobs-m1-mockups-cdlo`.
- [x] Update the design and the TODOs of this plan for each problem that
      the mockups show.
      Branch: `calummoore/labels-from-jobs-m1-mockups-cdlo`.

The screenshots and the check logs of this milestone are under
`.context/labels-from-queued-jobs/` in the workspace of its branch.

## Milestone 2: Documentation and protocol

Depends on: 1

The protocol docs state the new requirements and the decisions in force.
The crate docs state the new webhook event.

- [ ] Add a section "Labels from jobs" to `docs/protocol/labels.md`: the
      detection, the switch, the prefix rules, the deleted template, the
      origin, the removal after 30 days, the notices, and Decisions 2 to 8
      with their rejected options. Change "The customer
      adds a label in the dashboard" to name both ways.
- [ ] Update `docs/protocol/security.md`, "GitHub App permissions": the
      "Actions" read permission also gives the `workflow_job` event, and
      ciproxy reads only its labels, repository, and workflow name.
- [ ] Update the App settings list in `crates/ciproxy-api/README.md` and
      `crates/ciproxy-control-plane/README.md`: subscribe to
      `workflow_job`.
- [ ] Update `crates/ciproxy-github/scale-sets.md` and
      `crates/ciproxy-control-plane/github-workers.md`, which say that the
      App needs no optional event subscription.
- [ ] Update `crates/ciproxy-github/README.md` with the new event and the
      create path. Fix its stale list of three default labels to five, at
      the label count and at the free job disk of each default label.
- [ ] Update the site docs `ts/site/src/content/docs/docs/reference/labels.mdx`
      and `ts/site/src/content/docs/docs/reference/github-app.md`.

## Milestone 3: Spike, the first job of a new label

Depends on: none

This answers the unknown fact of Decision 8. It uses a test GitHub App
and a test organization, and it changes no product code. The probe
scripts in `crates/ciproxy-github/scripts/` give the setup: the App JSON
with its ID and private key, and the disposable repository
`Firna-AI/ciproxy-spike`.

- [ ] Queue a job with a label that has no scale set. Then create the
      scale set with the code of `crates/ciproxy-github/src/app/bindings.rs`
      and open its message session.
- [ ] Record whether GitHub sends the waiting job to the new scale set,
      and after how long. Record the job counts that GitHub sends with the
      session and with each message.
- [ ] When GitHub does not send the job, register one runner on the scale
      set and start no VM. Record whether GitHub then offers the job.
- [ ] When that does not wake the job, start one runner, and record whether
      it takes the job.
- [ ] Save the evidence under `.context/labels-from-queued-jobs/`. Add the
      result and the option that it selects to Decision 8.

## Milestone 4: Store

Depends on: 2

- [ ] Add a migration: the workspace switch on the settings row, the
      prefix rule table, the label origin columns, and the missing label
      table. The origin of a label from a job keeps the name, the platform,
      and the size of its template as ciproxy copied them, and a missing
      label of a refused name keeps the refusal of GitHub. Seed the two
      starting rules for each workspace. Make the unique index of active
      label names use the lower-case name.
- [ ] Add the starting rules where `default_labels` in
      `crates/ciproxy-github/src/app/installation.rs` makes the default
      labels.
- [ ] Add the store interface and the Postgres code for the rules, the
      switch, the origin, and the missing labels, with tests.
- [ ] Link each rule to the row of its template label. Read the values of
      a deleted template from its row, or from an active label of the same
      name, as Decision 6E says. The delete in
      `crates/ciproxy-store-pg/src/dashboard/resources.rs`, `retire`, stays
      as it is.
- [ ] Add the read of the last job time of each automatic label, and the
      query of the automatic labels whose last job is more than 30 days
      old, as Decision 7F says.
- [ ] Add a store test with two names that differ only in case.
- [ ] Require the checked label type of Milestone 5 at every store write
      of a label: `LabelStore::create_label`, `LabelStore::update_label`,
      and the default labels of a new registration. Then no writer that
      skips the App can save a label that breaks the size and platform
      rules.

## Milestone 5: One create path

Depends on: none

This keeps the behaviour of the dashboard.

- [x] Move the create flow out of `crates/ciproxy-api/src/handlers/labels.rs`,
      `create`, into one function that the API and the webhook call.
      Branch: `calummoore/labels-from-jobs-m5-create-path-c9d4`.
- [x] Keep the API tests green, and add a test of the moved function.
      Branch: `calummoore/labels-from-jobs-m5-create-path-c9d4`.

## Milestone 6: The `workflow_job` webhook

Depends on: 4, 5

- [ ] Add the `workflow_job` payload type to
      `crates/ciproxy-github/src/app/webhook.rs`. Read only the action, the
      labels, the installation, the repository, and the workflow name.
- [ ] Dispatch the event in `crates/ciproxy-github/src/hooks.rs`, and add it
      to the event list in `crates/ciproxy-github/src/redelivery.rs`.
- [ ] Find the workspace from the installation. Skip a repository that the
      workspace does not allow, and skip a public repository.
- [ ] For a job with one missing `ciproxy` label, pick the rule, then
      create the label through the create path, or record a missing label
      with its reason, and with the refusal of GitHub for a refused name.
      Record a job that names a `ciproxy` label beside other labels as a
      missing label, also when the workspace has that label.
- [ ] Retry the scale set reconcile of each saved label that has no
      binding. This covers the `Unreconciled` error of `create_label`, and
      a restart or a dropped request between the store write and the
      reconcile, which returns no error. Today `Maintenance::reconcile` in
      `crates/ciproxy-api/src/maintenance.rs` retries only workspaces with
      retired labels.
- [ ] Skip a `workflow_job` delivery older than 24 hours in the recovery
      pass. Count the extra history pages that the event adds, and check
      that the pass stays inside the GitHub rate limit.
- [ ] Test the cases: an existing label, a new label, the macOS rule, the
      switch off, a refused name, a job with two labels, an existing label
      beside another label, two names that differ only in case, two jobs
      with one new name, a deleted template that gives its saved values,
      and a deleted label that comes back.

## Milestone 7: API

Depends on: 4

- [ ] Add the endpoints that read and change the switch and the prefix
      rules. Refuse a prefix that does not start with `ciproxy`, and a
      remove or a new prefix of a starting rule. Add the origin to the
      label view. Add the new labels from jobs with their templates, and the
      missing labels, to the Jobs data.
- [ ] Add the template state of each rule, active or deleted, to the rule
      view, and the removal date to the view of an automatic label.
- [ ] Run `npm --prefix ts run api:generate`.

## Milestone 8: Dashboard

Tags: ui

Depends on: 1, 7

- [ ] Build the "New labels" section and the rule dialog in
      `ts/app/src/screens/settings/`, as the mockups show.
- [ ] Show the origin and the removal date of an automatic label in the
      label list and in its edit dialog, and a deleted template in the rule
      list.
- [ ] Add the notices to `ts/app/src/view/jobs-notices.ts` and
      `ts/app/src/screens/jobs/live-notices.tsx`.
- [ ] Add tests beside the view code, and check the screens in a browser.

## Milestone 9: The first job, after the spike

Depends on: 3, 6

- [ ] Build what the spike selects under Decision 8: nothing more, E, or
      B. Build it in the one create path, so that it also serves a label
      that an Admin adds. Remove this milestone when the spike shows that
      GitHub sends the waiting job to the new scale set.

## Milestone 10: Removal of unused automatic labels

Depends on: 4, 5

This builds Decision 7F.

- [ ] Add the hourly removal worker to the control plane. It deletes each
      automatic label whose last job is more than 30 days old, through the
      dashboard delete, and then reconciles the scale sets.
- [ ] Test a label at 29 and at 31 days, a label with no job, a label that
      the customer edited, and a removed label that a new job brings back.

## Milestone 11: Verification, commit, review, and pull request

Depends on: every other milestone

- [ ] Run the targeted tests and the complete gate named in `AGENTS.md`.
- [ ] Commit with Conventional Commits and push the branch.
- [ ] Review the complete local diff against `origin/main` with the
      `implementation-review` skill after the push. Report the findings,
      then apply the fix rule: fix the `fix now` findings, record
      follow-up items under `plans/follow-ups/` for the rest, re-review
      once, and report.
- [ ] Delete this plan when the `plans` skill says, under "Deleting the
      plan".
- [ ] Open the pull request. Its description gives the decisions and the
      design calls of this plan with their dates, a permalink to this plan,
      and the follow-up items that the change adds.

## Post-merge follow-up (non-blocking)

- [ ] Subscribe the production GitHub App to the `workflow_job` event in
      its GitHub settings.
- [ ] Smoke-test in production: push a workflow with a new `ciproxy` label
      to an allowed repository, and check the label and the notice.
