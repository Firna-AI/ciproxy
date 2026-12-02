import { defineScreen } from "@mokly/mokly";

import { related } from "../../../../components/related-docs.ts";
import { orgAddress } from "../../../../fixtures/org.ts";
import { LabelsScreen } from "../../../../screens/settings/labels.tsx";

const address = orgAddress("settings/labels");

const rationale =
  "A job whose label the workspace lacks never reaches a ciproxy runner: it waits on GitHub, and GitHub cancels it after 24 hours. So ciproxy creates a missing label that starts with ciproxy, from the first job that asks for it, and a switch can turn that off. A new label copies a template label of the workspace, so the label dialog stays the one place that sets a size. A rule picks the template by the start of the name, so that a macOS name gets a macOS label. The longest prefix wins, and names match without case, as GitHub matches labels.";

export const addRule = defineScreen({
  slug: "add-rule",
  title: "Add a rule",
  description:
    "Cal Moore adds the rule ciproxy-large, so that a missing label such as ciproxy-large-e2e copies ciproxy-large: Linux, 8 vCPU, 32 GB, and 60 GB of free disk. The picker offers the labels of the workspace, and its hint gives the platform and the size that new labels get. Cancel returns to the list, and Add rule opens the list with the new rule.",
  rationale,
  relatedDocs: related("labels", "security"),
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="add-rule" />
  ),
});

export const ruleAdded = defineScreen({
  slug: "rule-added",
  title: "A new rule",
  description:
    "The list after Cal Moore adds the rule ciproxy-large in the add dialog. New labels shows it beside the two rules that every workspace starts with, with the platform and the size that new labels get from ciproxy-large: Linux, 8 vCPU, 32 GB, and 60 GB of free disk. The labels stay as they are, because a rule picks the template of the labels that ciproxy creates later.",
  rationale:
    "The rules sort by prefix, so ciproxy-large comes between ciproxy and ciproxy-macos, and the order does not decide which rule applies. The longest prefix that a name starts with wins, so ciproxy-large-e2e gets the rule ciproxy-large, and a name such as ciproxy-lint still gets the rule ciproxy.",
  relatedDocs: related("labels"),
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="rule-added" />
  ),
});

export const prefixRefused = defineScreen({
  slug: "prefix-refused",
  title: "A prefix that does not start with ciproxy",
  description:
    "Cal Moore types e2e for the jobs of E2E. The field says that every prefix starts with ciproxy and offers ciproxy-e2e, and Add rule waits for such a prefix. Before the error, the hint says what the prefix does.",
  rationale:
    "ciproxy ignores each label that does not start with ciproxy, because other runners serve those labels. So a rule with another prefix would never apply.",
  relatedDocs: related("labels"),
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="prefix-refused" />
  ),
});

export const editStartingRule = defineScreen({
  slug: "edit-starting-rule",
  title: "Edit a starting rule",
  description:
    "The dialog of the rule ciproxy, one of the two rules that every workspace starts with. Its prefix shows with a lock, and the dialog has no Remove rule. Its template can change, for example to ciproxy-medium, so that new labels get 4 vCPU. The rule ciproxy-macos keeps its prefix and stays in the same way. The row of the rule opens this dialog.",
  rationale:
    "Without the rule ciproxy, a name that no other rule matches gets no template. Without the rule ciproxy-macos, a macOS name falls to the rule ciproxy and gets a Linux label, and its jobs fail.",
  relatedDocs: related("labels"),
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="edit-starting-rule" />
  ),
});

export const switchOff = defineScreen({
  slug: "switch-off",
  title: "Create labels from jobs is off",
  description:
    "An Admin turned off Create labels from jobs. The rules stay as they are. While the switch is off, ciproxy creates no label for a job, and Jobs names each missing label that a job asks for. The notice of such a label on Jobs opens this page for an Admin.",
  rationale:
    "Labels from jobs is on in each workspace, because most workspaces would never find the setting. A typo then becomes a real label, and any person with push access to an allowed repository can add labels, so the switch lets a workspace turn it off.",
  relatedDocs: related("labels", "security"),
  address,
  render: (_props, context) => (
    <LabelsScreen viewport={context.viewport} state="switch-off" />
  ),
});
