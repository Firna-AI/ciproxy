// The pages of the Labels tab: the lists that its states show and that its
// dialogs open over. A page holds the labels, the Boat account, the machines
// that decide the fit, the banner, the open requests of the Members tab, and
// the New labels section. It names the dialog that each of its controls
// opens, with the page of its Cancel and the page after its save, and a
// control without one is a plain button. The pages of labels from jobs open
// only the dialogs over the same page. The lists that were there before them
// keep their links, also where they open a dialog over the main list, such as
// Edit of ciproxy-large on the macOS list.

import type { ReactNode } from "react";

import { paths } from "../../components/paths.ts";
import { usageBanner } from "../../components/usage-banner.tsx";
import { automaticLabels, newLabel } from "../../fixtures/label-rules.ts";
import { macScene } from "../../fixtures/macs.ts";
import { machineScenes, type Machine } from "../../fixtures/machines.ts";
import {
  labels,
  macosLabel,
  macosLabels,
  nothingFitsLabel,
  type Label,
} from "../../fixtures/settings.ts";
import type { LabelDialogRecord } from "./label-dialog.tsx";
import type { NewLabelsScene } from "./new-labels.tsx";
import { sections } from "./new-labels-scenes.ts";

/** What one state of the Labels tab shows. */
export type LabelsScene = {
  /** The labels of the list. */
  labels: readonly Label[];
  /** The workspace has a Boat account. */
  boat: boolean;
  /** The machines that decide where jobs run and how many of a size fit. */
  machines: readonly Machine[];
  /** The banner of the page, such as a passed soft limit. */
  banner?: ReactNode;
  /** The open requests for access, which the Members tab counts. */
  openRequests: number;
  /** The add dialog that Add label opens, when it has a screen. */
  addLabel?: LabelDialogRecord;
  /** The dialog that Edit of each label opens, by the name of the label. */
  edits: Readonly<Record<string, LabelDialogRecord>>;
  /** The switch and the rules, with the dialogs of Add rule and the rows. */
  newLabels: NewLabelsScene;
  /** The dialog, while it is open over the page. */
  overlay?: ReactNode;
};

/** The label dialogs of the Labels tab, each over the page that opens it. */
export const labelDialogs = {
  /** Edit of ciproxy-large, over the main list. */
  editLarge: {
    mode: "edit",
    screen: paths.editLabel,
    cancel: paths.settings,
    save: paths.settings,
  },
  /** Add label: a size that fits no machine. */
  addBoatOnly: {
    mode: "no-machine-fits",
    screen: paths.noMachineFits,
    cancel: paths.settings,
    save: paths.settings,
  },
  /** More free disk for ciproxy-medium, after office-mini-1 joined. */
  largerDisk: {
    mode: "mixed-machines",
    screen: paths.mixedMachines,
    cancel: paths.settings,
    save: paths.settings,
  },
  /** A name that the GitHub label rules refuse, so Add label waits. */
  refusedName: {
    mode: "refused-name",
    screen: paths.refusedName,
    cancel: paths.settings,
  },
  /** Edit of ciproxy-32vcpu, which nothing fits, over the list with it. */
  editNothingFits: {
    mode: "nothing-fits",
    screen: paths.nothingFits,
    cancel: paths.labelWaits,
    save: paths.labelWaits,
  },
  /** Edit of ciproxy-large without a Boat account. */
  editLargeNoBoat: {
    mode: "edit",
    screen: paths.editLabelNoBoat,
    cancel: paths.labelsNoBoat,
    save: paths.labelsNoBoat,
  },
  /** Add label with macOS picked, in the what-if with a Mac. */
  addMacos: {
    mode: "add-macos",
    screen: paths.addMacosLabel,
    cancel: paths.labelsMacos,
    save: paths.labelsMacos,
  },
  /** Edit of ciproxy-macos. */
  editMacos: {
    mode: "edit-macos",
    screen: paths.editMacosLabel,
    cancel: paths.labelsMacos,
    save: paths.labelsMacos,
  },
  /** Edit of ciproxy-large-e2e, which ciproxy created for a job. */
  editFromJob: {
    mode: "automatic",
    screen: paths.editAutomaticLabel,
    cancel: paths.automaticLabels,
    save: paths.automaticLabels,
  },
} satisfies Readonly<Record<string, LabelDialogRecord>>;

/** Four machines pass the three of Team, so a banner offers the add-on. */
const overMachines = usageBanner("over-machines", "other");

/** The tab on 18 November, on the busy afternoon. Its controls open nothing. */
const base: LabelsScene = {
  labels,
  boat: true,
  machines: machineScenes.steady,
  openRequests: 0,
  edits: {},
  newLabels: sections.starting,
};

/** The main list, without the request for access of the list state. */
const main: LabelsScene = {
  ...base,
  addLabel: labelDialogs.addBoatOnly,
  edits: { "ciproxy-large": labelDialogs.editLarge },
  newLabels: sections.main,
};

/** The pages of the Labels tab. */
export const pages = {
  base,
  main,
  /** The main list after office-mini-1 joined as the fourth machine. */
  fourMachines: {
    ...main,
    machines: machineScenes.fourMachines,
    banner: overMachines,
  },
  /** The list after mokly-ai added ciproxy-32vcpu, which nothing fits. */
  labelWaits: {
    ...base,
    labels: [...labels, nothingFitsLabel],
    addLabel: labelDialogs.addBoatOnly,
    edits: {
      "ciproxy-large": labelDialogs.editLarge,
      [nothingFitsLabel.name]: labelDialogs.editNothingFits,
    },
  },
  /** The what-if after a setup that skipped Boat. */
  noBoat: {
    ...base,
    boat: false,
    edits: { "ciproxy-large": labelDialogs.editLargeNoBoat },
  },
  /** The what-if with mac-studio-1 and the default macOS labels. */
  macos: {
    ...base,
    labels: [...labels, ...macosLabels],
    machines: macScene,
    banner: overMachines,
    addLabel: labelDialogs.addMacos,
    edits: {
      "ciproxy-large": labelDialogs.editLarge,
      [macosLabel.name]: labelDialogs.editMacos,
    },
  },
  /** The main list while it loads. */
  loading: { ...base, addLabel: labelDialogs.addBoatOnly },
  /** The main list after the add dialog added the rule ciproxy-large. */
  ruleAdded: { ...base, newLabels: sections.ruleAdded },
  /** The main list after an Admin turned the switch off. */
  switchOff: { ...base, newLabels: sections.switchOff },
  /** The what-if with labels from jobs. */
  fromJobs: {
    ...base,
    labels: [...labels, ...automaticLabels],
    edits: { [newLabel.name]: labelDialogs.editFromJob },
    newLabels: sections.fromJobs,
  },
  /** The what-if of a deleted template. */
  deletedTemplate: { ...base, newLabels: sections.deletedTemplate },
} satisfies Readonly<Record<string, LabelsScene>>;
