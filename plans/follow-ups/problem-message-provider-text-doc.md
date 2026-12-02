# Problem message doc forbids GitHub refusal text

- **Severity:** Low. **Effort:** Small. **Confidence:** High.
  **Harder later:** No.
- **Kind:** Outside the scope.
- **Added:** 2026-12-02, from the review of the branch
  `calummoore/labels-from-jobs-m5-create-path-c9d4`, pull request #150,
  the check of finding 5.
- **Source:** Review.
- **Category:** Docs or spec.
- **Location:** `crates/ciproxy-api/src/error.rs:16`.
- **Reason:** `main` already had the same doc comment and the same
  response, so the branch did not cause it.

- **Background:** `Problem` is the error body of every dashboard route.
  The doc comment of its `message` field says "Safe explanation with no
  credentials or provider response body." When GitHub refuses a new label
  name, the API returns 422 `github_label_refused` with GitHub's exception
  message, because `docs/protocol/labels.md` says that the dialog shows the
  refusal of GitHub.
- **Problem:** The code comment contradicts the requirement and the code.
- **Impact if no action:** A reader can remove GitHub's text from the
  response to follow the comment, and break the label dialog.
- **Root question:** What does the `message` field promise about provider
  text?
- **Options:**
  - **A.** Change the comment: the message holds no credentials, and it
    holds provider text only where a requirement shows that text to the
    workspace, such as a refused label name. Effort: Small.
- **Left out:** Removing GitHub's text from the response, because the
  labels doc requires it. Only one real option exists.
- **Wider fix:** None. The `documentation` skill already says to keep code
  comments true.
- **Previous examples:** None found.
- **Recommendation:** A.
- **Action:** fix after merge, apply A, because it is a one-line comment
  outside the branch's files.
