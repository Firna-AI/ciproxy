# Live check of public repositories and forks

- **Severity:** High. **Effort:** Medium. **Confidence:** Medium.
  **Harder later:** No.
- **Kind:** Post-merge task.
- **Added:** 2026-12-02, from the branch
  `calummoore/support-public-repos-sepq`, the live-check milestone of its
  plan.
- **Location:** None. The check runs against a deployed control plane.
- **Reason:** The check needs a disposable public repository, a fork of it,
  an own machine, and a Boat account, which the branch session did not
  have.

- **Terms:**
  - **Fork rule:** a public-pool job is trusted only when the head
    repository id of its run equals the repository id. ciproxy refuses each
    other public-pool job before its first step.
  - **Public placement:** "Boat only", the default, or "Your machines and
    Boat".
- **Background:** The tests cover each part with fakes. The C# proof runs
  the real patched GitHub Worker and checks that a refused job fails with
  the log text and no step. No test runs the whole path on GitHub.
  `docs/protocol/job-routing.md`, sections "Public placement" and "Refused
  jobs", give the expected behaviour.
- **Task:**
  1. Turn on "Also allow public repositories" for a disposable
     organization, with "Boat only".
  2. Push to a public repository with a job on `runs-on: ciproxy`. While
     the job runs, check that no runner starts on an own machine. Check
     that the job runs on Boat and passes.
  3. Open a pull request from a fork that runs the same job. Check that the
     job fails before its first step, that its log has the refusal text and
     the `runs-on` line, and that the dashboard shows "Refused: fork" and
     "Counts as no start".
  4. Change the placement to "Your machines and Boat" and repeat step 3 on
     an own machine.
- **Impact if no action:** A difference between GitHub and the fakes can
  stay hidden until a customer turns the switch on.
- **Needs:** A disposable organization with the GitHub App, a public
  repository and a fork from another account, and a connected Boat
  account. Step 4 also needs one own machine with a Linux image of handoff
  format 3. The pinned image in `image/pins.env` is older, and
  `plans/follow-ups/agent-cache-area-integration.md` builds and pins the
  new one.
- **Done when:** Steps 2 to 4 pass.
- **Related:**
  - `plans/follow-ups/public-runner-group-probe.md`: needs the same
    organization and can run in the same session.
  - `plans/follow-ups/macos-public-repos-handoff-v3.md`: does the same
    check on a Mac.
  - `plans/follow-ups/agent-cache-area-integration.md`: gives the Linux
    image that step 4 needs.
  - `plans/follow-ups/public-boat-only-placement-race.md`: step 4 changes
    the placement, where that race happens.
