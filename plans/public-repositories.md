# Public repositories

Status: Active. The user approved this plan on 22 November 2026, in the
words "impl milestone 1". On branch `calummoore/support-public-repos-sepq`,
no pull request yet. The pull
request that completes the work deletes this plan, as the `plans` skill
says.

ciproxy runs GitHub Actions jobs on the own machines of a customer first,
and on Boat sandboxes when those machines are busy. Today it runs the jobs
of private repositories only, as
[Repository access](../docs/protocol/security.md#repository-access) says.
This plan lets each organization of a workspace also allow its public
repositories. ciproxy then runs the trusted jobs of those repositories and
refuses each job whose code comes from a fork.

Contract owners: the protocol docs under `docs/protocol/`, the
[mockups](../docs/mockups/README.md), the [README](../README.md), and the
README of each crate and package that a milestone changes.

## Terms

- **public repository:** a GitHub repository that every GitHub user can
  read, and so can fork.
- **fork job:** a job of a workflow run whose head repository is not the
  repository of the run. GitHub's workflow-run API gives the head
  repository. A fork job usually comes from a pull request of a person
  outside the repository.
- **trusted job:** a job of a public repository that is not a fork job,
  for example a `push` job or a `pull_request` job from a branch of the
  repository itself.
- **public runner group:** the second managed runner group of an
  organization. It holds the public repositories that the customer allows.
- **public placement:** where the trusted jobs of public repositories run:
  "Your machines and Boat" or "Boat only". "Your machines" is the product
  copy for own machines, as in the label dialog.

## How GitHub applies its rules

These facts come from the GitHub docs and changelog, read on 22 November
2026. The links are at the end of this section.

- A runner group lets a public repository use its runners only when its
  `allows_public_repositories` field is true. The create form of GitHub
  leaves it off. ciproxy sets it to false today, in
  `crates/ciproxy-github/src/rest/groups.rs`.
- When no runner group lets a repository use a label, GitHub keeps the job
  queued, and cancels it after 24 hours.
- GitHub advises to use self-hosted runners with private repositories only,
  because a pull request from a fork can run code on the runner.
- A pull request from a fork can change its workflow files, also
  `runs-on`. So it can ask for any label that the repository can use.
- In a public repository, GitHub holds fork pull request runs for approval
  by default only when the author has never had a change merged into the
  repository. One merged typo fix removes this check.
- A `pull_request` run from a fork gets no secrets and a read-only token.
- A `pull_request_target` run gets the secrets. Since 8 December 2025 its
  workflow file always comes from the default branch.
- `actions/checkout` v7 refuses fork code in `pull_request_target` and
  `workflow_run` runs, unless the workflow opts out.
- From 2 December 2026, GitHub blocks `pull_request_target` in every public
  repository, unless an Actions event policy allows it.
- GitHub gives a waiting job to any idle runner of its label, and cannot
  take it back. So a job that ciproxy refuses fails. It does not move to a
  GitHub-hosted runner.

Sources:
[runner groups](https://docs.github.com/en/enterprise-cloud@latest/admin/github-actions/getting-started-with-github-actions-for-your-enterprise/getting-started-with-self-hosted-runners-for-your-enterprise),
[fork approval](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository),
[`pull_request_target` source](https://github.blog/changelog/2025-11-07-actions-pull_request_target-and-environment-branch-protections-changes/),
[checkout v7](https://github.blog/changelog/2026-06-18-safer-pull_request_target-defaults-for-github-actions-checkout/),
[`pull_request_target` block](https://github.blog/changelog/2026-11-02-pull_request_target-blocked-by-default-december-2/),
[execution protections](https://github.blog/changelog/2026-09-17-workflow-execution-protections-in-github-actions-generally-available/).

## Decisions

User decisions, 21 and 22 November 2026:

1. **Trusted jobs only.** ciproxy runs the trusted jobs of an allowed public
   repository and refuses each fork job. Rejected: fork jobs on Boat only,
   fork jobs on every runner with a warning, and private repositories only.
2. **The value is speed and size.** The main case is macOS on own Macs,
   because GitHub can take a long time to start a hosted macOS job. The
   "support mac os" workspace adds own Macs.
3. **Billing:** a trusted job of a public repository counts as a start, as
   a private job does. The savings report leaves out public repositories,
   because GitHub-hosted standard runners are free for them.
4. **Settings:** each organization gets its own switch, "Also allow public
   repositories", off by default, with the risk text beside it. Rejected:
   public repositories in the same list as private ones, with no switch.
5. **Placement:** each organization chooses the public placement, "Own
   machines and Boat" or "Boat only". "Boat only" is the default. A public
   macOS job needs "Your machines and Boat", because ciproxy has no cloud
   Macs. Rejected: the same runners for every repository, and Boat only for
   every organization.
6. **Fork rule:** ciproxy refuses every job of a public repository whose
   head repository is not the repository of the run. The rule covers
   `pull_request_target` too. Rejected: refusing only `pull_request` runs.
7. **Refusal:** a refused job fails at once, before its first step. Its log
   says why, and gives the `runs-on` line below. The dashboard shows the
   job as "Refused: fork". Rejected: a job that waits until GitHub cancels
   it, because a warm runner can still take it.

The `runs-on` line that the docs give for fork pull requests:

```yaml
runs-on: ${{ github.event.pull_request.head.repo.fork && 'ubuntu-latest' || 'ciproxy' }}
```

Design calls, my calls, 22 November 2026:

- **Two runner groups.** The private group keeps
  `allows_public_repositories: false`. A new public group has it true, and
  holds only the allowed public repositories. Reason: a public repository
  can never reach the private group, also during the five minutes before a
  visibility refresh. Rejected: one group with public access, because one
  wrong refresh then opens every runner.
- **Fork rule per runner group.** ciproxy applies the fork rule to every job
  of a scale set in the public group, from the run facts of the GitHub API.
  It never trusts the job VM for these facts. Reason: a repository that
  turns public is refused by GitHub in the private group, and a job in the
  public group always gets the rule.
- **Missing facts refuse.** When ciproxy cannot read the run facts of a job
  in the public group, or GitHub has no head repository, it refuses the job.
  Reason: the safe default for unknown code.
- **Private repositories keep their rules.** The fork rule does not apply to
  private repositories. Reason: a fork of a private repository belongs to a
  person who can read the organization's repository, and GitHub runs no
  fork workflow there unless the organization allows it.
- **A refused job counts no start.** Reason: the customer gets no work from
  it. The Boat sandbox of a refused job still costs Boat seconds, and the
  spend limit counts them.
- **The savings report leaves out every public job.** It leaves out their
  starts, minutes, alternative costs, and Boat cost. The machine cost and
  the tier price stay whole. Reason: no fair share of a fixed cost exists,
  and the claim stays conservative.
- **Public repositories follow the choice of the organization.** With the
  switch on, "All" includes every visible public repository, and
  "Selected" lists public repositories beside private ones. Reason: a
  customer can then allow one public repository alone.
- **Warm runners serve the private runner group only.** Reason: no warm
  runner waits on an own machine for public jobs, and the warm runner
  count stays one count.
- **The job VM network answers item 2.** A job VM reaches public IPv4 only.
  It cannot reach IPv6, private networks, metadata addresses, other job
  VMs, or the host, except its machine cache. `agent.md` now says so.
- **One refusal value.** The protocol gets one `Refused` job decision, which
  the own-machine guest, the Boat sandbox, and the macOS runner all use.
  Reason: one rule, tested once.

Implementation design, my calls, 23 November 2026. A code map before
Milestone 3 found the facts that these calls follow.

- **I1. Organization columns.** `organizations` gets
  `public_repositories BOOLEAN NOT NULL DEFAULT false` and
  `public_placement TEXT NOT NULL DEFAULT 'boat'`, with a check for `boat`
  and `machines`. The store type is
  `PublicRepositories { allowed, placement }`, with a default of off and
  Boat only. The `Organization` field uses `#[serde(default)]`, because the
  lifecycle outbox keeps whole `Organization` values as JSON.
- **I2. `RepositoryAccess` keeps its two choices.** `AllPrivate` then means
  every visible repository of an allowed visibility: private, and public
  while the switch is on. `Selected` ids can name public repositories.
  Reason: no rename of a stored and wire value. The doc comments say the new
  meaning.
- **I3. Scale-set pool.** `scale_sets` gets
  `pool TEXT NOT NULL DEFAULT 'private'`, with a check for `private` and
  `public`. The unique key `(organization_id, label_id)` becomes
  `(organization_id, label_id, pool)`. `ScaleSet` and `RegistrationTarget`
  get `pool: RunnerPool`. Reason: today one organization has one scale set
  for each label, so a second group needs a second scale set.
- **I4. Public group.** Its name is the private group name of the
  environment with the suffix `-public`:
  `ciproxy-<app id>-<organization id>-public`, with
  `allows_public_repositories: true`. It holds the public repositories
  that the access allows. When the switch is off, ciproxy retires the
  scale sets of the public pool. The group stays on GitHub with no scale
  set, so no runner takes a job through it. Rejected: deleting the group,
  because it needs another REST call and adds nothing to the safety.
- **I5. The fork rule is one pure function.** A job of the public pool is
  trusted only when its run facts have a head repository with the same id
  as the repository of the run. Each other public-pool job, also one whose
  repository is missing from the snapshot, gets
  `JobPreparationOutcome::Refused { organization_id, reason: Fork }`.
  ciproxy derives a refusal from the pool and the saved run facts. It stores
  no separate refusal flag. Reason: the job page and metering then use the
  same rule as the runner.
- **I6. Handoff format 3.** `JobDecision::Refused { reason }` and the
  socket decision `refused` are new. The handoff format becomes 3, and the
  Worker probe becomes `ciproxy-handoff-protocol-3`. Reason: a Worker of
  format 2 does not know `refused`, so it must not run on a new agent.
- **I7. The Worker fails a refused job.** The source hook returns the
  refusal. A second patch point, after the job context exists, writes the
  log text of decision 7 and completes the job as failed with no step.
- **I8. The agent never releases a public-pool job to GitHub.** The start
  command of a runner says its pool. When the control connection drops,
  the agent keeps a public-pool job waiting before its first step, instead
  of `GitHubOnly`. Reason: `GitHubOnly` would run the steps of a fork job.
- **I9. Boat hook for the public pool only.** A Boat sandbox of the public
  pool runs the source hook, as an own machine does. The guest posts
  `JobStarting` to a new control-plane endpoint,
  `/hooks/boat/job-start`, with its exit-report token. The endpoint
  answers `pending`, `github_only`, or `refused`. The guest asks again
  after `pending`. A private-pool sandbox keeps the stock Worker. Reason: a
  private Boat job then does not wait for the control plane.
- **I10. Scaler.** A job of the public pool with "Boat only" gets no own
  machine, and starts on Boat at once with no overflow wait. Warm runners
  serve private-pool targets only.
- **I11. Metering.** Metering facts carry the pool and the derived refusal.
  A refused job is not a start. Public-pool jobs stay out of the savings
  aggregates: starts, minutes, alternative costs, and Boat cost. A separate
  daily count holds the public jobs that the report leaves out.
- **I12. Item 1 stays open.** The probe needs a disposable GitHub
  organization and App, which this session does not have.

## Open items

- **Item 1: one label in two runner groups.** "Boat only" needs a scale set
  of the same label in each group. A live probe must show that GitHub lets
  two scale sets of one organization share a name in different groups, and
  that a public job reaches only the public one. If GitHub refuses, the
  public scale sets need their own names, and the plan comes back to the
  user. Milestone 4 runs the probe first.
- **Item 2: the network of a job VM.** Answered in Milestone 1 from the
  [VM network guide](../crates/ciproxy-agent/host-preparation.md#vm-network).

## Milestone 1: Documentation and protocol

Depends on: none

- [x] Rewrite [Repository access](../docs/protocol/security.md#repository-access)
      with decisions 1, 4, 5, and 6 and the design calls.
- [x] Add the refusal of decision 7 and the placement of decision 5 to
      `job-routing.md` and `labels.md`.
- [x] Add decision 3 and the start rule of a refused job to `metering.md`.
- [x] Answer item 2 in `agent.md`, or add a follow-up item.
- [x] Change the README and the smoke-check guides that say "private
      repositories only". Only `overflow-smoke.md` said so. The other
      guides use a private repository, which stays correct.
      Branch: `calummoore/support-public-repos-sepq`.

## Milestone 2: Mockups

Depends on: 1

- [x] Add the switch, the placement choice, and the risk text to the
      Repositories screen, `docs/mockups/src/screens/settings/repositories.tsx`.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Add the "Refused: fork" job state to the Jobs mockups: the job page
      and a History row, in `docs/mockups/src/entries/app/jobs/refused/`.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Show public repositories apart in the savings report mockup, in
      `docs/mockups/src/entries/app/savings/public-jobs/`.
      Branch: `calummoore/support-public-repos-sepq`.

## Milestone 3: Protocol and store

Depends on: 1

- [x] Add `JobDecision::Refused` with a reason to `ciproxy-protocol`, and
      the same outcome to `JobPreparationOutcome`. Snapshot both with
      `insta`. The handoff format is now 3.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Add the public switch and the public placement to the repository
      policy of each organization in `ciproxy-store-interface` and
      `ciproxy-store-pg`, with a migration. Existing organizations get the
      switch off. The same migration adds the scale-set pool of I3.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Save the visibility of each repository at refresh. The refresh
      already saves it in `github_repositories.private`, so no change was
      needed.
      Branch: `calummoore/support-public-repos-sepq`.

## Milestone 4: GitHub integration

Depends on: 3

- [ ] Run the probe of item 1 against a disposable organization.
      Not run: the probe needs a disposable GitHub organization and App,
      which this session does not have, as I12 says.
- [x] Create and update the public group with
      `allows_public_repositories: true`. Give it only the allowed public
      repositories. When the customer turns the switch off, ciproxy retires
      the scale sets of the public pool and keeps the group, as I4 says.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Create a scale set for each label in the public group.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Return the `Refused` outcome for a fork job of the public group, from
      `crates/ciproxy-github/src/assignments.rs`. The rule itself is in
      `crates/ciproxy-store-interface/src/fork_rule.rs`, so that metering
      and the job views can use it.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Test each row of the fork rule: `push`, a same-repository pull
      request, a fork pull request, `pull_request_target`, missing facts,
      and a repository that turned public.
      Branch: `calummoore/support-public-repos-sepq`.

## Milestone 5: Scaler and runners

Depends on: 4

- [x] Start the runners of the public group as the public placement says.
      "Boat only" starts no runner on an own machine.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] End a refused job in the own-machine guest, before the first step,
      with the log text of decision 7. The start command names the pool,
      and the agent keeps a public-pool job waiting until the control
      plane decides, as I8 says. The Worker fails a refused job as I7 says.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Add a job-start hook to the Boat sandbox runner that waits for the
      decision of the control plane and ends a refused job. Only a sandbox
      of the public pool gets the job-start URL and the source hook, as I9
      says. The route is `POST /hooks/boat/job-start`.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Give the macOS workspace the `Refused` value and the hook contract.
      Sent on 23 November 2026 to the session "support mac os" of the
      workspace "support mac os", branch `calummoore/support-mac-os-kq1u`.
      Branch: `calummoore/support-public-repos-sepq`.

## Milestone 6: Dashboard API

Depends on: 4

- [x] Add the switch, the placement, and the visibility of each repository
      to the settings wire types. Run `npm --prefix ts run api:generate`.
      The PUT body carries the access and the public choice together.
      ciproxy saves them only after GitHub accepts both groups and each
      scale set. Selected IDs of public repositories stay saved while the
      switch is off, with no runner.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Add the refused state to the job wire types: `refusal: "fork"`, with
      `counts_as_start: false`. The store derives it in SQL with the rule of
      I5.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Leave public repositories out of the savings report. Count no start
      for a refused job. The daily size totals keep `public_starts`, and the
      Savings page gives `public_jobs_left_out`.
      Branch: `calummoore/support-public-repos-sepq`.

## Milestone 7: Dashboard UI

Depends on: 2, 6

- [x] Build the switch, the placement, and the risk text in
      `ts/app/src/screens/settings/repositories-page.tsx`, as the mockup
      shows.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Show "Refused: fork" in the Jobs pages.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Check both in a browser, and save screenshots in the context folder.
      Branch: `calummoore/support-public-repos-sepq`.

## Milestone 8: Site docs

Depends on: 1

- [x] Add a guide to public repositories: the risk, the fork rule, the
      `runs-on` line, and the GitHub approval and event-policy settings.
      `ts/site/src/content/docs/docs/guides/public-repositories.md`.
      Branch: `calummoore/support-public-repos-sepq`.
- [x] Change the docs pages that say "private repositories only". The legal
      terms in `ts/site/src/data/legal-terms.ts` still say so, and wait for
      the user. Branch: `calummoore/support-public-repos-sepq`.

## Milestone 9: Live check

Depends on: 5, 7

- [ ] On a disposable public repository, check that a `push` job runs, that
      a fork pull request job fails before its first step, and that "Boat
      only" starts no runner on an own machine.
- [x] Run `cargo xtask check` with `DATABASE_URL` set. Passed on
      23 November 2026 with `--keep-going`, every phase.
      Branch: `calummoore/support-public-repos-sepq`.
