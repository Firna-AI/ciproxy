// The notices of labels from jobs above the live queue: a label that ciproxy
// created for a job, and a label that jobs asked for and ciproxy did not
// create, for each reason. Each notice names the label, and a line under it
// gives the workflow and the repository of the jobs with the day and the time
// of the newest one. A title says that jobs asked, because ciproxy cannot see
// whether they still wait. A new label names its template with its platform
// and its full size. A name that the switch kept out offers the switch to an
// Admin. A refused name
// gives the refusal of GitHub, as the label dialog does. A refused name and
// jobs that name more labels need a change in the workflow, so their notices
// have no action. Everyone but an Admin reads Ask an Admin in place of an
// action.

import type { ReactNode } from "react";

import { Notice } from "../../components/feedback.tsx";
import { paths } from "../../components/paths.ts";
import { dotSeparator, formatClock, formatDay } from "../../fixtures/format.ts";
import type { Repo } from "../../fixtures/jobs.ts";
import {
  missingLabels,
  newLabel,
  newLabelOrigin,
  ruleFor,
  rulesWithLarge,
  type MissingLabel,
} from "../../fixtures/label-rules.ts";
import type { Role } from "../../fixtures/members.ts";
import { platformName } from "../../fixtures/platform.ts";
import { JobSource } from "../settings/label-origin.tsx";
import { adminLink } from "./live-fact-notices.tsx";
import type { LiveState } from "./live-scenes.ts";
import { requestPhrase } from "./place-fact-notices.tsx";

export const labelNoticeStates = [
  "new-label",
  "label-switch-off",
  "label-refused",
  "label-more-labels",
] as const;

/** "1 job asked", "3 jobs asked": ciproxy cannot see whether they still wait. */
function jobsAsked(count: number): string {
  return count === 1 ? "1 job asked" : `${count} jobs asked`;
}

/** "on 18 November at 14:05": a notice can show a time of the day before. */
function onDayAt(date: Date): string {
  return `on ${formatDay(date)} at ${formatClock(date)}`;
}

/** A label name in a title, whole on one line. */
function Name({ children }: { children: string }) {
  return <span className="nowrap">{children}</span>;
}

/** The line under a notice: the workflow, the repository, and a time. */
function Source({
  source,
  time,
}: {
  source: { repo: Repo; workflow: string };
  time: string;
}) {
  return (
    <p className="caption notice-source">
      <JobSource source={source} />
      {dotSeparator}
      {time}
    </p>
  );
}

function LastJob({ missing }: { missing: MissingLabel }) {
  return (
    <Source source={missing} time={`last job ${onDayAt(missing.lastJobAt)}`} />
  );
}

function NewLabelNotice({ role }: { role: Role }) {
  const { template } = ruleFor(newLabel.name, rulesWithLarge);
  return (
    <Notice
      tone="info"
      title={
        <>
          ciproxy added the label <Name>{newLabel.name}</Name>
        </>
      }
      actions={adminLink(role, paths.editAutomaticLabel, "Edit label")}
    >
      <p>
        It copies the {platformName[template.platform]} label{" "}
        <Name>{template.name}</Name>, with {requestPhrase(template)}.
      </p>
      <Source
        source={newLabelOrigin}
        time={`added ${onDayAt(newLabelOrigin.createdAt)}`}
      />
    </Notice>
  );
}

export function labelNotice(state: LiveState, role: Role): ReactNode {
  switch (state) {
    case "new-label":
      return <NewLabelNotice role={role} />;
    case "label-switch-off": {
      const missing = missingLabels["switch-off"];
      return (
        <Notice
          tone="warning"
          title={
            <>
              {jobsAsked(missing.jobs)} for the missing label{" "}
              <Name>{missing.name}</Name>
            </>
          }
          actions={adminLink(role, paths.labelsFromJobsOff, "Turn on")}
        >
          <p>Create labels from jobs is off, so ciproxy did not add it.</p>
          <LastJob missing={missing} />
        </Notice>
      );
    }
    case "label-refused": {
      const missing = missingLabels.refused;
      return (
        <Notice
          tone="warning"
          title={`${jobsAsked(missing.jobs)} for a label name that GitHub refused`}
        >
          <p>
            GitHub refused <span className="inline-code">{missing.name}</span>.{" "}
            {missing.refusal} Change{" "}
            <span className="inline-code">runs-on</span> in the workflow.
          </p>
          <LastJob missing={missing} />
        </Notice>
      );
    }
    case "label-more-labels": {
      const missing = missingLabels["more-labels"];
      return (
        <Notice
          tone="warning"
          title={
            <>
              {jobsAsked(missing.jobs)} for <Name>{missing.name}</Name> with
              other labels
            </>
          }
        >
          <p>
            ciproxy runs a job that names one label. Change the workflow to{" "}
            <span className="inline-code">runs-on: {missing.name}</span>.
          </p>
          <LastJob missing={missing} />
        </Notice>
      );
    }
    default:
      return null;
  }
}
