# A public job can run after "Boat only" saves

- **Severity:** Medium. **Likelihood:** Rare. **Effort:** Large.
  **Confidence:** Medium. **Harder later:** No.
- **Kind:** Needs decision.
- **Added:** 2026-12-02, from the branch
  `calummoore/support-public-repos-sepq`, its security review.
- **Location:** `crates/ciproxy-scaler/src/lifecycle.rs:16-33` (the stops
  of obsolete runners, which apply only to an idle runner),
  `crates/ciproxy-control-plane/src/preparation.rs:52` (the call of the
  assignment decision), `crates/ciproxy-github/src/assignments.rs:45-70`
  (`AssignmentService::facts`), and
  `crates/ciproxy-store-pg/src/own_reservation.rs:52-79` (the placement
  check, which runs only when a runner is created).
- **Reason:** The fix adds a user-visible refusal reason, and the user did
  not choose between that and accepting the race.

- **Terms:**
  - **Public pool:** the scale sets of the public runner group of an
    organization. Only the allowed public repositories reach them.
  - **Public placement:** where the trusted jobs of public repositories run:
    "Boat only", the default, or "Your machines and Boat".
  - **Trusted job:** a public-pool job whose head repository is the
    repository of its run, so its code does not come from a fork.
- **Background:** `docs/protocol/security.md`, section "Public
  repositories", says: "With 'Boat only', no job of a public repository
  runs on an own machine." The scaler starts no public runner on an own
  machine under "Boat only". When an Admin changes the placement from "Your
  machines and Boat" to "Boat only", the scaler plans a stop of each idle
  public runner on an own machine.
- **Problem:** The stop applies only to an idle runner. If GitHub gives the
  runner a trusted public job before the stop finishes, the stop fails as
  busy. The preparation path then returns trusted facts, because neither
  `preparation.rs` nor `AssignmentService::facts` reads the placement. So
  one trusted public job runs on an own machine. Fork jobs are still
  refused. No test assigns a job to a runner after the placement changes.
- **Impact if no action:** A few trusted public jobs can run on an own
  machine in the seconds after a change to "Boat only". This breaks the
  rule above, but runs no code from a fork.
- **Root question:** How does ciproxy keep a public job off an own machine
  when the placement changes while a public runner waits there?
- **Options:**
  - **A.** Check the placement at assignment time, and add
    `RefusalReason::Placement`. The preparation path refuses a public-pool
    job on an own machine while the placement is "Boat only". The job
    fails before its first step, and the customer runs it again. No table
    saves a refusal today: the job views and metering derive it in SQL
    from the pool and the run facts
    (`crates/ciproxy-store-pg/src/fork_rule_sql.rs`), so this option also
    needs a saved refusal on the job. Other places to
    change: `RefusalReason` in `crates/ciproxy-protocol/src/jobs.rs:44`,
    `crates/ciproxy-api/src/handlers/job_views.rs`, the fork label in
    `ts/app/src/view/jobs-format.ts` and `ts/app/src/view/jobs-detail.ts`,
    and the log text in `image/runner-patch/CiproxyAssignment.cs`. Effort:
    Large.
  - **B.** Hold the job instead of refusing it: send no decision and stop
    the runner. GitHub then keeps the job on that runner until it times
    out, so the job fails late. Effort: Medium.
  - **C.** Accept the race and state it in `docs/protocol/security.md`.
    Effort: Small.
- **Left out:** Delaying the placement save until every public runner on
  own machines stops, because an assigned runner can take a long job and
  hold the save.
- **Wider fix:** A. It applies the placement at the one point that every
  path passes.
- **Previous examples:** None found.
- **Related:**
  - `plans/follow-ups/public-refusal-unknown-repository.md`: the same
    choice between a derived and a saved refusal. A saved refusal solves
    both.
  - `plans/follow-ups/public-pool-old-agent-check.md`: `RefusalReason` has
    no fallback value, so an old agent cannot read a new reason.
  - `plans/follow-ups/public-repositories-live-check.md`: its placement
    steps run where this race happens.
- **Recommendation:** A. The rule in the protocol doc then always holds.
- **Action:** ask the user, because the fix adds a user-visible refusal
  reason and a failed job.
