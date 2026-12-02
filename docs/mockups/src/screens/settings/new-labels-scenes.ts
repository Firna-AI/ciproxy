// The New labels section, the rule dialog, and the labels from jobs of each
// state of the Labels tab that differs from the main story. The main story
// shows the two starting rules with the switch on: Add rule opens the add
// dialog, and the rule ciproxy opens its dialog. The what-if with labels from
// jobs adds the rule ciproxy-large and the labels that ciproxy created for
// jobs. The what-if of a deleted template shows the rule ciproxy-render,
// whose template label mokly-ai deleted, and its dialog.

import { paths } from "../../components/paths.ts";
import {
  automaticLabels,
  ciproxyRule,
  deletedTemplateRule,
  deletedTemplateRules,
  largeRule,
  rulesWithLarge,
  startingRules,
} from "../../fixtures/label-rules.ts";
import type { Label } from "../../fixtures/settings.ts";
import type { NewLabelsScene } from "./new-labels.tsx";
import type { RuleDialogMode } from "./rule-dialog.tsx";

export const ruleStates = [
  "add-rule",
  "prefix-refused",
  "edit-starting-rule",
  "switch-off",
  "automatic",
  "edit-automatic",
  "edit-rule",
  "deleted-template",
  "edit-deleted-template",
] as const;
export type RuleState = (typeof ruleStates)[number];

/** The section of the main story and of the states without one of their own. */
export const mainNewLabels: NewLabelsScene = {
  rules: startingRules,
  on: true,
  add: paths.addRule,
  links: { [ciproxyRule.prefix]: paths.editStartingRule },
};

const withLabelsFromJobs: NewLabelsScene = {
  rules: rulesWithLarge,
  on: true,
  links: { [largeRule.prefix]: paths.editRule },
};

const withDeletedTemplate: NewLabelsScene = {
  rules: deletedTemplateRules,
  on: true,
  links: { [deletedTemplateRule.prefix]: paths.editDeletedTemplate },
};

export const newLabelsScenes: Readonly<Record<RuleState, NewLabelsScene>> = {
  "add-rule": mainNewLabels,
  "prefix-refused": mainNewLabels,
  "edit-starting-rule": mainNewLabels,
  "switch-off": { rules: startingRules, on: false, links: {} },
  automatic: withLabelsFromJobs,
  "edit-automatic": withLabelsFromJobs,
  "edit-rule": withLabelsFromJobs,
  "deleted-template": withDeletedTemplate,
  "edit-deleted-template": withDeletedTemplate,
};

/** The rule dialog that a state opens over the list. */
export const ruleDialogModes: Partial<Record<RuleState, RuleDialogMode>> = {
  "add-rule": "add",
  "prefix-refused": "prefix-refused",
  "edit-starting-rule": "edit-starting",
  "edit-rule": "edit",
  "edit-deleted-template": "edit-deleted",
};

/** The labels that ciproxy created for jobs, which the list adds. */
export const labelsFromJobs: Partial<Record<RuleState, readonly Label[]>> = {
  automatic: automaticLabels,
  "edit-automatic": automaticLabels,
  "edit-rule": automaticLabels,
};
