// The New labels section of each page of the Labels tab, and the rule dialogs
// that its controls open, each with its screen over the page that opens it,
// the page that Cancel opens, and the page after the save. The main list
// shows the two starting rules with the switch on: Add rule opens the add
// dialog of the rule ciproxy-large, whose Add rule shows the list with that
// rule, and the row of the rule ciproxy opens its dialog. The other lists of
// main show the same rules as plain buttons. The what-if with labels from jobs
// adds the rule ciproxy-large, and the what-if of a deleted template shows the
// rule ciproxy-render, whose template label mokly-ai deleted. In each, the row
// of that rule opens its dialog, and every other control is a plain button.

import { paths } from "../../components/paths.ts";
import {
  ciproxyRule,
  deletedTemplateRule,
  deletedTemplateRules,
  largeRule,
  rulesWithLarge,
  startingRules,
  type PrefixRule,
} from "../../fixtures/label-rules.ts";
import type { NewLabelsScene } from "./new-labels.tsx";
import { ruleDraft, type RuleDialogRecord } from "./rule-dialog.tsx";

/** The rule dialogs of the Labels tab, each over the page that opens it. */
export const ruleDialogs = {
  /** Add rule of the main list: Cal Moore adds the rule ciproxy-large. */
  add: {
    mode: "add",
    screen: paths.addRule,
    cancel: paths.settings,
    save: paths.ruleAdded,
  },
  /** The add dialog with e2e, which does not start with ciproxy. */
  prefixRefused: {
    mode: "prefix-refused",
    screen: paths.prefixRefused,
    cancel: paths.settings,
  },
  /** The row of the rule ciproxy on the main list. */
  editStarting: {
    mode: "edit-starting",
    screen: paths.editStartingRule,
    cancel: paths.settings,
    save: paths.settings,
  },
  /** The row of the rule ciproxy-large on the list with labels from jobs. */
  editLarge: {
    mode: "edit",
    screen: paths.editRule,
    cancel: paths.automaticLabels,
    save: paths.automaticLabels,
  },
  /** The row of the rule ciproxy-render, whose template is deleted. */
  editDeleted: {
    mode: "edit-deleted",
    screen: paths.editDeletedTemplate,
    cancel: paths.deletedTemplate,
    save: paths.deletedTemplate,
  },
} satisfies Readonly<Record<string, RuleDialogRecord>>;

/** A section whose Add rule and rows open no dialog. */
function plain(rules: readonly PrefixRule[], on = true): NewLabelsScene {
  return { rules, on, edits: {} };
}

/** The New labels section of each page of the Labels tab. */
export const sections = {
  /** The main list, the one list of main whose section opens rule dialogs. */
  main: {
    ...plain(startingRules),
    add: ruleDialogs.add,
    edits: { [ciproxyRule.prefix]: ruleDialogs.editStarting },
  },
  /** The other lists of main. */
  starting: plain(startingRules),
  /** The main list after Add rule, with the rule of the add dialog. */
  ruleAdded: plain([...startingRules, ruleDraft(ruleDialogs.add.mode)]),
  /** The main list after an Admin turned the switch off. */
  switchOff: plain(startingRules, false),
  /** The what-if with labels from jobs. */
  fromJobs: {
    ...plain(rulesWithLarge),
    edits: { [largeRule.prefix]: ruleDialogs.editLarge },
  },
  /** The what-if of a deleted template. */
  deletedTemplate: {
    ...plain(deletedTemplateRules),
    edits: { [deletedTemplateRule.prefix]: ruleDialogs.editDeleted },
  },
} satisfies Readonly<Record<string, NewLabelsScene>>;
