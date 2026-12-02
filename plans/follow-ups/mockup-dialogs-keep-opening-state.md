# Mockup dialogs open over the wrong list

- **Severity:** Low. **Effort:** Medium. **Confidence:** High.
  **Harder later:** No.
- **Kind:** Needs decision.
- **Added:** 2026-12-02, from the review of the branch
  `calummoore/labels-from-jobs-m1-mockups-cdlo`, pull request #152, the
  checks of findings 2 and 3.
- **Source:** Review.
- **Category:** Mockup.
- **Location:** `docs/mockups/src/screens/settings/labels.tsx:149`,
  `docs/mockups/src/screens/settings/label-list.tsx:51`,
  `docs/mockups/src/screens/settings/label-dialog.tsx:79`, `:91`, and `:111`,
  and `docs/mockups/src/screens/settings/organization-dialogs.tsx:21`.
- **Reason:** These dialogs and lists were on `main` before that branch,
  and changing their links changes existing mockup screens.

- **Terms:**
  - **Catalogue screen:** one static mockup state with a fixed path. Its
    links name other catalogue paths.
  - **Scene record:** one object that holds everything that a state shows,
    such as the labels, the banner, and the destinations of its dialogs.
    `docs/mockups/src/screens/machines/machine-scenes.tsx` uses one.
- **Background:** A mockup dialog shows a list behind it, and its Cancel
  and save buttons link to catalogue screens. The labels-from-jobs branch
  gave the new Labels states one scene record each, so their dialogs keep
  the list of the page that opened them.
- **Problem:**
  - On the macOS and label-waits Labels lists, Add label and Edit of
    `ciproxy-large` open dialogs over the main list. That list does not
    show the Macs or `ciproxy-32vcpu`, and Cancel returns to it.
  - Add label in the no-machine-fits and add-macos states, and Save label
    in the mixed-machines state, open a list without the change.
  - The organization dialog footer sends both Cancel and the action of
    Rename and Take out to the Organizations tab, which shows no change.
- **Impact if no action:** Saving and cancelling look the same, and a
  dialog seems to change the workspace behind it.
- **Root question:** How does every mockup dialog keep the state that
  opened it and show the result of its save?
- **Options:**
  - **A.** Move the macOS and label-waits lists onto the scene records of
    the Labels tab. A state without its own dialog screens shows plain
    buttons. Effort: Small.
  - **B.** A, plus one shared dialog footer under
    `docs/mockups/src/components/`. Its Cancel page is required, and its
    save page is optional. With no save page, the save button stays a
    plain button. Move the label, rule, and organization dialogs to it,
    and add a result screen where a save shows a change. Effort: Medium.
- **Left out:** A policy check that a save never links to its Cancel page,
  because B removes the case by its type.
- **Wider fix:** B.
- **Previous examples:** Commit `f1af6213`, the Clear cache dialog, and
  `plans/follow-ups/machine-clear-cache-scene-links.md`.
- **Recommendation:** B.
- **Action:** ask the user, because B changes existing mockup screens on
  `main`.
