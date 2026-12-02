# The macOS image page says 200 GB

- **Severity:** Medium. **Effort:** Small. **Confidence:** High.
  **Harder later:** No.
- **Kind:** Outside the scope.
- **Added:** 2026-12-02, from the branch `calummoore/swap-support-3dll`,
  review finding 14, which the finding check moved outside the scope.
- **Source:** Review.
- **Category:** Docs or spec.
- **Location:** `docs/protocol/agent-images-macos.md:79` and
  `docs/protocol/job-routing-capacity.md:21`.
- **Reason:** The swap branch moved the text word for word, and the
  conflict was already on `main`.

- **Terms:**
  - **Standard macOS image:** the macOS job image variant with a 100 GB
    logical disk, which both deployment environments offer. The full
    variant has a 200 GB disk.
  - **Logical disk size:** the disk size that the guest sees, apart from
    the bytes that the disk takes on the Mac.
- **Background:**
  - `docs/protocol/agent-images-macos.md` holds the macOS image rules. The
    swap branch moved them there from `docs/protocol/agent-images.md`
    without a change of words.
  - That page says the image disk "is now planned at 200 GB", and that the
    fixed disk is "a proposal until the user decides it".
  - `image/macos/pins.env` gives the full variant `DISK_BYTES=200000000000`
    and the standard variant `STANDARD_DISK_BYTES=100000000000`.
  - `plans/follow-ups/macos-first-image-publish.md` records that both
    environments offer the standard variant.
  - `docs/protocol/job-routing-capacity.md` already says that the default
    macOS image budget holds one standard image, a 100 GB disk, and links
    to that page. `docs/protocol/labels.md` and
    `plans/follow-ups/macos-label-disk-above-image.md` already treat the
    fixed disk as decided.
- **Problem:** The macOS image page gives a 200 GB disk and calls the fixed
  disk a proposal, but the published image has a 100 GB disk, and the
  capacity and label rules treat the fixed disk as decided.
- **Impact if no action:** A reader gets two disk sizes and two statuses
  for the image that runs macOS jobs.
- **Root question:** How can a reader tell which disk a macOS job uses?
- **Options:**
  - **A.** Say that each release supplies its fixed logical disk size, and
    link the capacity rule for the standard image. Remove the proposal
    text after the user confirms the fixed-disk decision. Effort: Small.
  - **B.** State both variant sizes and the current deployment choice on
    the page. Cost: the page needs an update when a variant size changes.
    Effort: Small.
- **Left out:** A 200 GB standard build, because the recorded choice keeps
  the image small enough for a Mac with 256 GB of storage.
- **Wider fix:** None. The `documentation` skill already requires the
  protocol to state the decision in force.
- **Previous examples:** `plans/follow-ups/docs-guide-linux-image-scope.md`.
- **Recommendation:** A. The manifest of each release is then the one
  source of its size.
- **Action:** ask the user, because A removes the "proposal" status of the
  fixed disk, and no recorded user decision settles it.
