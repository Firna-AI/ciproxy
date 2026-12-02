// A label that ciproxy created for a job: the workflow and the repository of
// the job, and the day on which ciproxy removes the label unless a job uses it
// first. The label list shows them under the size of such a label, and its
// edit dialog under its name. An Admin edits such a label as any other, and it
// keeps these lines after the edit. A label that comes back after its removal
// copies its template again, so the dialog says that the changes go with it.

import { dotSeparator } from "../../fixtures/format.ts";
import { repositoryName, type Repo } from "../../fixtures/jobs.ts";
import { removalDay } from "../../fixtures/label-rules.ts";
import type { JobOrigin } from "../../fixtures/settings.ts";

/**
 * "E2E · mokly-ai/mokly": the workflow and the repository of a job. A line
 * breaks after the dot, never inside the repository.
 */
export function JobSource({
  source,
}: {
  source: { repo: Repo; workflow: string };
}) {
  return (
    <>
      {source.workflow}
      {dotSeparator}
      <span className="nowrap">{repositoryName(source.repo)}</span>
    </>
  );
}

export function OriginLines({ origin }: { origin: JobOrigin }) {
  return (
    <>
      <span className="caption">
        From a job of <JobSource source={origin} />
      </span>
      <span className="caption">
        Removed on {removalDay(origin)} unless a job uses it
      </span>
    </>
  );
}

/** The lines of the list in the edit dialog, and what a removal does. */
export function OriginNote({ origin }: { origin: JobOrigin }) {
  return (
    <div className="origin-note">
      <OriginLines origin={origin} />
      <span className="caption">
        A label that comes back copies its template again, without your changes.
      </span>
    </div>
  );
}
