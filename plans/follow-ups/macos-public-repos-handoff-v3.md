# macOS runners need the public-repository refusal

- **Severity:** High. **Effort:** Medium. **Confidence:** High.
  **Harder later:** No.
- **Kind:** Post-merge task.
- **Added:** 2026-11-23, from `calummoore/support-mac-os-kq1u`, the end of
  the plan `plans/macos-own-machines.md`. Updated on 2026-12-02 by the
  branch `calummoore/support-public-repos-sepq`, which brings the contract
  to `main`.
- **Location:** `image/macos/pins.env:6` (`STANDARD_IMAGE_ID`),
  `image/macos/package-guest.sh`, `image/runner-patch/prepare-source.py`,
  `crates/ciproxy-guest`, and
  `ts/site/src/content/docs/docs/reference/macos-image.md`.
- **Reason:** A new standard image needs a Mac build host, the signing
  identity, and a test Mac, which the public repositories branch did not
  have.

- **Terms:**
  - **Public pool:** the scale sets of the public runner group of an
    organization. Only allowed public repositories reach them.
  - **Handoff protocol:** the version of the messages between the runner
    hook, the guest program, and the agent. The agent checks it in the
    guest's hello.
  - **Worker probe:** the argument `ciproxy-handoff-protocol-3`, which
    `runner-entry.sh` passes to the patched Worker before the runner
    starts. A Worker of another format stops the start.
  - **Public placement:** where trusted public jobs run: "Boat only" or
    "Your machines and Boat".
  - **Standard image:** the macOS job image with Xcode that own Macs run.
- **Background:**
  - Public-pool jobs from a fork are refused before their first step. The
    contract: `RefusalReason::Fork`, `JobDecision::Refused`,
    `HANDOFF_PROTOCOL_VERSION` 3, the Worker probe
    `ciproxy-handoff-protocol-3`, and `RunnerSpec.pool`.
  - The agent side is shared code, so it also covers Macs.
  - The Worker patch has a second patch point that completes a refused job
    as Failed with no step. The macOS Worker is built by the same
    `prepare-source.py`.
  - The pinned standard image
    `macos26-arm64-20261117.0516-runner-2.338.2-xcode-26.6-standard-v2` has
    handoff protocol 2. The agent accepts only a guest of handoff protocol
    3 (`crates/ciproxy-agent/src/vsock_stream.rs:91-92`), so a Mac with
    that image runs no job until a new image ships.
  - `image/macos/guest/runner-entry.sh` and
    `image/runner-patch/tests/overlay-load.py` already probe
    `ciproxy-handoff-protocol-3`.
  - Public macOS jobs need the placement "Your machines and Boat", because
    Boat has no macOS. With "Boat only", a public macOS job stays queued.
- **Task:**
  1. Check that both patch points apply to the `osx-arm64` Worker build,
     and run the runner-patch tests on a Mac.
  2. Check that the macOS guest speaks handoff protocol 3 over vsock.
  3. Build, publish, and pin a new standard image in
     `image/macos/pins.env`.
  4. On the test Mac, run a public-pool job from a fork (refused before its
     first step) and one from the same repository (runs).
  5. State the macOS placement rule in
     `ts/site/src/content/docs/docs/reference/macos-image.md`.
- **Impact if no action:** No Mac runs a job, private or public, because
  the agent refuses the guest of the old image.
- **Needs:** A Mac build host with the signing identity, a test Mac, and a
  disposable organization with a public repository and a fork.
- **Done when:** A new standard image of handoff protocol 3 is pinned, and
  steps 4 and 5 are done.
- **Related:**
  - `plans/follow-ups/public-repositories-live-check.md`: the same check
    on Linux and Boat.
  - `plans/follow-ups/macos-first-image-publish.md`: the same
    publish-and-pin of the standard image.
