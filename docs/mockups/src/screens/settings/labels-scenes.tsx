// The states of the Labels tab, with one scene record each, built from the
// pages of labels-pages.ts. A page state shows its page. A dialog state is
// the scene of the page that opens the dialog, with the dialog over it, so
// the list behind the dialog and Cancel match that page. A label dialog
// counts the fit on the machines and the Boat account of its page, and a rule
// dialog offers the labels of its page in its picker.
//
// The main list is the moment of 18 November, when a request for access
// waits on the Members tab. Over it, dialogs edit ciproxy-large, add a label
// that fits no machine, raise the free disk of ciproxy-medium after
// office-mini-1 joined, and add a label whose name GitHub refuses. The edit
// of ciproxy-32vcpu, which nothing fits, opens over the list with that label.
// A what-if without a Boat account shows the list and the edit of
// ciproxy-large, whose jobs run on the machines only. A what-if with a Mac
// shows the list with the macOS labels, the add dialog with macOS picked, and
// the edit of ciproxy-macos. The rule dialogs and the New labels section of
// each page come from new-labels-scenes.ts. Add rule of the add dialog over
// the main list opens the list with the new rule.

import { openRequests } from "../../fixtures/members.ts";
import { LabelDialog, type LabelDialogRecord } from "./label-dialog.tsx";
import { labelDialogs, pages, type LabelsScene } from "./labels-pages.ts";
import { ruleDialogs } from "./new-labels-scenes.ts";
import { RuleDialog, type RuleDialogRecord } from "./rule-dialog.tsx";

export const labelsStates = [
  "list",
  "edit-label",
  "no-machine-fits",
  "nothing-fits",
  "label-waits",
  "mixed-machines",
  "refused-name",
  "no-boat",
  "no-boat-edit",
  "macos",
  "add-macos",
  "edit-macos",
  "loading",
  "error",
  "add-rule",
  "rule-added",
  "prefix-refused",
  "edit-starting-rule",
  "switch-off",
  "automatic",
  "edit-automatic",
  "edit-rule",
  "deleted-template",
  "edit-deleted-template",
] as const;
export type LabelsState = (typeof labelsStates)[number];

/** The page with a label dialog open over it. */
function withLabelDialog(
  page: LabelsScene,
  dialog: LabelDialogRecord,
): LabelsScene {
  return {
    ...page,
    overlay: (
      <LabelDialog dialog={dialog} machines={page.machines} boat={page.boat} />
    ),
  };
}

/** The page with a rule dialog open over it. */
function withRuleDialog(
  page: LabelsScene,
  dialog: RuleDialogRecord,
): LabelsScene {
  return {
    ...page,
    overlay: <RuleDialog dialog={dialog} labels={page.labels} />,
  };
}

export function labelsScene(state: LabelsState): LabelsScene {
  switch (state) {
    case "list":
      return { ...pages.main, openRequests: openRequests.length };
    case "edit-label":
      return withLabelDialog(pages.main, labelDialogs.editLarge);
    case "no-machine-fits":
      return withLabelDialog(pages.main, labelDialogs.addBoatOnly);
    case "mixed-machines":
      return withLabelDialog(pages.fourMachines, labelDialogs.largerDisk);
    case "refused-name":
      return withLabelDialog(pages.main, labelDialogs.refusedName);
    case "label-waits":
      return pages.labelWaits;
    case "nothing-fits":
      return withLabelDialog(pages.labelWaits, labelDialogs.editNothingFits);
    case "no-boat":
      return pages.noBoat;
    case "no-boat-edit":
      return withLabelDialog(pages.noBoat, labelDialogs.editLargeNoBoat);
    case "macos":
      return pages.macos;
    case "add-macos":
      return withLabelDialog(pages.macos, labelDialogs.addMacos);
    case "edit-macos":
      return withLabelDialog(pages.macos, labelDialogs.editMacos);
    case "loading":
      return pages.loading;
    case "error":
      return pages.base;
    case "add-rule":
      return withRuleDialog(pages.main, ruleDialogs.add);
    case "rule-added":
      return pages.ruleAdded;
    case "prefix-refused":
      return withRuleDialog(pages.main, ruleDialogs.prefixRefused);
    case "edit-starting-rule":
      return withRuleDialog(pages.main, ruleDialogs.editStarting);
    case "switch-off":
      return pages.switchOff;
    case "automatic":
      return pages.fromJobs;
    case "edit-automatic":
      return withLabelDialog(pages.fromJobs, labelDialogs.editFromJob);
    case "edit-rule":
      return withRuleDialog(pages.fromJobs, ruleDialogs.editLarge);
    case "deleted-template":
      return pages.deletedTemplate;
    case "edit-deleted-template":
      return withRuleDialog(pages.deletedTemplate, ruleDialogs.editDeleted);
  }
}
