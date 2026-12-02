import { defineScreen } from "@mokly/mokly";

import { related } from "../../../../components/related-docs.ts";
import { orgAddress } from "../../../../fixtures/org.ts";
import { JobsLiveScreen } from "../../../../screens/jobs/jobs-live.tsx";

const address = orgAddress("jobs");

/** What ciproxy keeps of a name that it cannot create, for every reason. */
const kept =
  "When ciproxy cannot create a label that jobs ask for, it keeps the name, the reason, the workflow, the repository, the time of the newest job, and a count.";

/** Which jobs count, for every reason. */
const counted =
  "ciproxy cannot see whether the jobs still wait, so they count in no figure. Only the jobs of the repositories that the workspace allows count, and public repositories never count.";

/** The end of the notice when the switch is off or GitHub refused the name. */
const untilLabel =
  "The notice shows each name until the label exists, or until 24 hours pass after the newest job, because GitHub cancels a job that waits for 24 hours.";

const missing = `${kept} ${untilLabel} ${counted}`;

export const newLabel = defineScreen({
  slug: "new-label",
  title: "A new label from a job",
  description:
    "The what-if of labels from jobs at 14:32 on 18 November. At 14:05, a job of E2E in mokly-ai/mokly asked for ciproxy-large-e2e, which the workspace lacked. The rule ciproxy-large picked ciproxy-large as the template, so ciproxy created the label as its copy. The notice names the label, its template with the platform and the size as ciproxy copied them, and the workflow and the repository of the job. Edit label opens the dialog of the label for an Admin.",
  rationale:
    "A label from a job can come from a typo, and any person with push access to an allowed repository can add one, so the whole workspace learns of each new label.",
  relatedDocs: related("labels", "security"),
  address,
  render: (_props, context) => (
    <JobsLiveScreen viewport={context.viewport} state="new-label" />
  ),
});

export const switchOff = defineScreen({
  slug: "switch-off",
  title: "A missing label while the switch is off",
  description:
    "Two jobs of Docs in mokly-ai/mokly ask for ciproxy-docs, which the workspace lacks; the newest one asked at 14:20. Create labels from jobs is off, so ciproxy created no label. Turn on opens the switch in Settings for an Admin.",
  rationale: missing,
  relatedDocs: related("labels", "security"),
  address,
  render: (_props, context) => (
    <JobsLiveScreen viewport={context.viewport} state="label-switch-off" />
  ),
});

export const refusedName = defineScreen({
  slug: "refused-name",
  title: "A label name that GitHub refused",
  description:
    "Three jobs of Bench in mokly-ai/mokly ask for ciproxy large, with a space. GitHub refused the name, so ciproxy created no label. The title names the jobs and the name, and says that GitHub refused it. ciproxy keeps the refusal of GitHub with the name, and the body gives it word for word, as the label dialog shows it: A label name cannot have spaces. The way forward is a change of runs-on in the workflow, so the notice has no action.",
  rationale: `${missing} ciproxy checks the name of a label from a job with GitHub, as it checks a label from the dashboard. It keeps the refusal of GitHub with the name and shows it, as the label dialog does, so the person sees which rule the name breaks.`,
  relatedDocs: related("labels", "security"),
  address,
  render: (_props, context) => (
    <JobsLiveScreen viewport={context.viewport} state="label-refused" />
  ),
});

export const moreLabels = defineScreen({
  slug: "more-labels",
  title: "Jobs that name more than one label",
  description:
    "Two jobs of Release in mokly-ai/mokly-cloud name ciproxy-release beside other labels in runs-on. A ciproxy runner has one label, so GitHub never gives such a job to it, and ciproxy creates no label for it. The same notice shows when the workspace has the label, as for runs-on: [self-hosted, ciproxy], and it ends 24 hours after the newest such job. The notice gives the runs-on that works, so it has no action.",
  rationale: `${kept} ciproxy acts only on a job that names exactly one label. A job that names a ciproxy label beside other labels gets this notice also when the workspace has that label, because GitHub never gives such a job to a ciproxy runner. So this notice ends 24 hours after its newest job, because GitHub cancels a job that waits for 24 hours, and not when the label exists. ${counted}`,
  relatedDocs: related("labels", "security"),
  address,
  render: (_props, context) => (
    <JobsLiveScreen viewport={context.viewport} state="label-more-labels" />
  ),
});

export const viewer = defineScreen({
  slug: "viewer",
  title: "A missing label, seen by a Viewer",
  description:
    "Jonas Weber, a Viewer, sees the notice of ciproxy-docs. In place of Turn on, he reads Ask an Admin, because only an Admin changes Settings.",
  rationale:
    "Every role sees the notices of labels from jobs, and only the role that may change the setting gets its action.",
  relatedDocs: related("labels", "security"),
  address,
  render: (_props, context) => (
    <JobsLiveScreen
      viewport={context.viewport}
      state="label-switch-off"
      role="viewer"
    />
  ),
});
