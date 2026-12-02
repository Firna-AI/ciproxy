# Job pages miss one public refusal case

- **Severity:** Low. **Likelihood:** Rare. **Effort:** Small.
  **Confidence:** High. **Harder later:** No.
- **Kind:** Fix after merge.
- **Added:** 2026-12-02, from the branch
  `calummoore/support-public-repos-sepq`.
- **Location:** `crates/ciproxy-github/src/assignments.rs:58-70`
  (`AssignmentService::facts`),
  `crates/ciproxy-store-interface/src/fork_rule.rs` (`job_refusal` and its
  doc comment), `crates/ciproxy-store-pg/src/fork_rule_sql.rs` (the SQL
  form of the rule, `refused_sql!`), and its three uses:
  `crates/ciproxy-store-pg/src/job_views.rs:131` and
  `crates/ciproxy-store-pg/src/metering/facts.rs:58` and `:76`.
- **Reason:** The case needs a public job of a repository that the
  repository snapshot does not hold, which a refresh fixes within five
  minutes.

- **Terms:**
  - **Repository snapshot:** the repositories that the GitHub App can see,
    saved at each refresh in the table `github_repositories`, keyed by
    `(organization_id uuid, github_id int8)`.
  - **Public pool:** the scale sets of the public runner group.
- **Background:** The control plane decides each own-machine job in
  `AssignmentService::facts`. It refuses a public-pool job when the fork
  rule does not trust it, and also when its repository is missing from the
  snapshot. The Boat job-start endpoint
  (`crates/ciproxy-control-plane/src/boat_job_start.rs:106-110`) also
  refuses when the scale set is missing. The job pages and metering derive
  the refusal in SQL from the pool and the saved run facts only.
- **Problem:** The SQL form cannot see the snapshot. So a public-pool job
  of a repository that is missing from the snapshot is refused, but the
  job page shows its GitHub result without "Refused: fork", and metering
  counts it as a start. A job whose scale set is missing has no pool in
  the SQL join, so it shows no refusal either.
- **Impact if no action:** In a rare window, one job shows the wrong state
  and counts as a start.
- **Root question:** How do the job pages and metering show every refusal
  of the control plane?
- **Options:**
  - **A.** Add the snapshot condition to `refused_sql!`: refused also when
    no `github_repositories` row with the job's organization and
    repository id exists. Effort: Small.
  - **B.** Save the refusal on the job record when the control plane
    refuses, and read it in the job views and metering. Effort: Medium.
- **Left out:** Only two approaches exist: derive the refusal from more
  facts, or save it. A third, showing no refusal, is today's state.
- **Wider fix:** B. A saved refusal also covers each later refusal reason.
- **Previous examples:** None found.
- **Related:** `plans/follow-ups/public-boat-only-placement-race.md`: a new
  refusal reason there needs the same choice between a derived and a saved
  refusal.
- **Recommendation:** A. It closes the gap with one condition.
- **Action:** fix after merge, apply A, because the window is short and
  the cost is one start.
