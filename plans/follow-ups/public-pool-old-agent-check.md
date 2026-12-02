# An old agent treats public runners as private

- **Severity:** Low. **Likelihood:** Rare. **Effort:** Medium.
  **Confidence:** High. **Harder later:** Yes.
- **Kind:** Fix after merge.
- **Added:** 2026-12-02, from the branch
  `calummoore/support-public-repos-sepq`, its security review.
- **Location:** `crates/ciproxy-protocol/src/runners.rs` (`RunnerSpec.pool`,
  `#[serde(default)]`), `crates/ciproxy-protocol/src/version.rs` (the
  protocol version), `crates/ciproxy-gateway/src/versions.rs` (the
  versions that the gateway accepts), and
  `crates/ciproxy-scaler/src/capacity.rs` (`eligible`).
- **Reason:** ciproxy is not in production, so no old agent exists yet.

- **Terms:**
  - **Public pool:** the scale sets of the public runner group. Only
    allowed public repositories reach them.
- **Background:** The control plane tells the agent the pool of each runner
  in `RunnerSpec.pool`. An agent that knows the pool never releases a
  public-pool job to run without a decision, and it saves each refusal.
- **Problem:** `pool` defaults to private, and the protocol version did not
  change. An agent built before the field would accept a public runner as
  private. It would then release a waiting public job as GitHub-only when
  its control connection drops (`release_pending_jobs`, the behaviour that
  `plans/follow-ups/host-decision-disconnect-test.md` covers), and it
  cannot read a `Refused` outcome. Only the guest check of handoff format 3
  (`crates/ciproxy-agent/src/vsock_stream.rs:91-92`) stops this, and it works
  only when the machine runs a new image. `eligible` checks neither the
  agent nor the image.
- **Impact if no action:** After the launch, a machine with an old agent
  could run the steps of a fork job.
- **Root question:** How does the control plane start public runners only
  on agents that know the public pool?
- **Options:**
  - **A.** The agent reports a capability list with `public_pool` in its
    hello. The store saves it for each machine, and the scaler starts a
    public runner only on a machine with it. Effort: Medium, because no
    table saves agent facts other than the `agent_version` text.
  - **B.** Raise `ProtocolVersion::CURRENT`. That value is also the
    agent-to-guest version: `vsock_stream.rs:91` and `observations.rs:134`
    require the guest's version to equal it, so every guest of an older
    image would fail. The gateway accepts the current version and one
    before it. Effort: Large.
- **Left out:** Refusing old agents completely, because private jobs need
  no new agent.
- **Wider fix:** A. A capability list also covers later features, such as
  a new refusal reason.
- **Previous examples:** `plans/follow-ups/macos-older-agent-warm-runners.md`
  is another case of an agent from before a new fact: there, an older Mac
  agent does not report image free bytes.
- **Related:**
  - `plans/follow-ups/macos-older-agent-warm-runners.md`: an older agent
    lacks a fact that the control plane needs. One capability check can
    serve both.
  - `plans/follow-ups/public-boat-only-placement-race.md`: a new refusal
    reason has the same problem with old agents.
  - `plans/follow-ups/host-decision-disconnect-test.md`: covers the
    release on a disconnect that an old agent applies to public jobs.
- **Recommendation:** A. It closes the gap without a break of old guests.
- **Action:** fix after merge, apply A, because no old agent exists before
  the launch.
