import { defineScreen } from "@mokly/mokly";

import { related } from "../../../../components/related-docs.ts";
import { orgAddress } from "../../../../fixtures/org.ts";
import { LabelsScreen } from "../../../../screens/settings/labels.tsx";

const address = orgAddress("settings/labels");

const removal =
  "ciproxy removes a label that it created for a job after 30 days without a job, counted from its newest job, or from its creation while no job ran. A job that asks for the name again brings the label back. The list shows the day of the removal, so the workspace sees why a label goes. The number of labels has no limit.";

export const labels = defineScreen({
  slug: "labels",
  title: "Labels from jobs",
  description:
    "A what-if of 18 November, 14:32: mokly-ai uses labels from jobs since 3 November, and Cal Moore added the rule ciproxy-large. ciproxy created three labels for jobs. Each names the workflow and the repository of its job, and the day on which ciproxy removes it unless a job uses it. ciproxy-evals came from Evals in mokly-labs/eval-runner, and its newest job ran on 4 November, so it goes on 4 December. ciproxy-large-e2e came from E2E in mokly-ai/mokly at 14:05, as a copy of ciproxy-large. No job ran on ciproxy-lint yet, so its day counts from its creation on 16 November. The labels sort by size, as every label does. Edit of ciproxy-large-e2e and the row of the rule ciproxy-large open their dialogs.",
  rationale: removal,
  relatedDocs: related("labels", "security"),
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="automatic" />
  ),
});

export const editLabel = defineScreen({
  slug: "edit-label",
  title: "Edit a label from a job",
  description:
    "The dialog of ciproxy-large-e2e, which ciproxy created for a job. It is the dialog of every label: the name and the platform show with a lock, and the size, the places, and When nothing fits can change. Under the name, it says as the list does that the label came from a job of E2E in mokly-ai/mokly and goes on 18 December unless a job uses it. A third line says that a label that comes back copies its template again, without the changes. After the save, the label still names its job and its removal day. The notice of the new label on Jobs opens this dialog.",
  rationale: `${removal} An edit keeps the label a label from a job, so ciproxy still removes it, and a job that brings it back gets the values of its template again. So the dialog says both before the save, because the changes go with a removal.`,
  relatedDocs: related("labels"),
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="edit-automatic" />
  ),
});

export const editRule = defineScreen({
  slug: "edit-rule",
  title: "Edit a rule that an Admin added",
  description:
    "The dialog of the rule ciproxy-large, which Cal Moore added. Its prefix can change, and Remove rule leads the footer. The picker offers every label of the workspace, also the labels from jobs. Cancel and Save rule return to the list.",
  rationale:
    "Only the two rules that every workspace starts with keep their prefix and stay. A rule that an Admin added is a choice of the workspace, so the workspace can change it or remove it.",
  relatedDocs: related("labels"),
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="edit-rule" />
  ),
});

const deletedRationale =
  "A rule keeps its deleted template, so the rule keeps working, and a macOS rule never gives a Linux label. A delete keeps the values of the label, and ciproxy copies them, or an active label of the same name when one exists again. So a delete needs no step for the rules, and it never stops the template from coming back.";

export const deletedTemplate = defineScreen({
  slug: "deleted-template",
  title: "A rule whose template is deleted",
  description:
    "A what-if of 18 November: mokly-ai gave its render jobs ciproxy-16vcpu and added the rule ciproxy-render with it as the template. On 16 November, an Admin deleted ciproxy-16vcpu, so the list no longer shows it. The rule keeps it, marks it Deleted, and says what new labels get: Linux, 16 vCPU, 32 GB, and 120 GB of free disk, the values of the deleted label. A label from it allows your machines and Boat, as a new Linux label does. The row of the rule opens its dialog.",
  rationale: deletedRationale,
  relatedDocs: related("labels"),
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="deleted-template" />
  ),
});

export const editDeletedTemplate = defineScreen({
  slug: "edit-deleted-template",
  title: "Edit a rule whose template is deleted",
  description:
    "The dialog of the rule ciproxy-render. The picker keeps ciproxy-16vcpu as the current choice, and its hint says that the label is deleted and what new labels get. The picker also offers the labels of the workspace, so an Admin can pick an active template. Cancel and Save rule return to the list.",
  rationale: deletedRationale,
  relatedDocs: related("labels"),
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="edit-deleted-template" />
  ),
});
