// The dialog that edits a label or adds one: its name, its size, where its
// jobs may run, and what they do when nothing fits. The disk of the size is
// the free disk of each job, with its least value as the hint, and the line
// under it gives the VM disk with the current image, as the answer to item 77
// says. Before the save, it says how many jobs of the size one machine runs,
// or that no machine fits it, or that no machine and no Boat size fits it. A
// label name follows the GitHub label rules and never changes, as design call
// 33 says: the add dialog refuses a name that breaks the rules, and the edit
// dialog shows the name with a lock, beside Delete label, which a rename uses.
// A label keeps its platform too: the add dialog asks for it, and the edit
// dialog shows it with a lock. A macOS label runs on the Macs only. The edit
// dialog of a label that ciproxy created for a job says under the name where
// the label came from and when ciproxy removes it, as the list does. The
// scene of the page under the dialog gives the machines and the Boat account
// that decide the fit, and the pages of Cancel and the save.

import { Action, LinkAction } from "../../components/actions.tsx";
import { Dialog } from "../../components/dialog.tsx";
import { TextField } from "../../components/fields.tsx";
import { unbroken } from "../../fixtures/format.ts";
import { newLabel } from "../../fixtures/label-rules.ts";
import type { Machine } from "../../fixtures/machines.ts";
import {
  boatOnlyLabel,
  labelNamed,
  largerMacosLabel,
  macosLabel,
  nothingFitsLabel,
  refusedLabel,
  spaceRefusal,
  type Label,
} from "../../fixtures/settings.ts";
import { minimumFreeDiskGb } from "../../fixtures/sizes.ts";
import { diskText, vmDiskBytes } from "../../fixtures/vm-disk.ts";
import type { DialogPages } from "./dialog-pages.ts";
import { FitNote } from "./label-fit.tsx";
import { OriginNote } from "./label-origin.tsx";
import { LabelPlaces, PlatformField } from "./label-platform.tsx";

/** The label that a dialog shows, and whether it adds or edits it. */
export type LabelDialogMode =
  | "edit"
  | "no-machine-fits"
  | "nothing-fits"
  | "mixed-machines"
  | "refused-name"
  | "add-macos"
  | "edit-macos"
  | "automatic";

/** A label dialog over a page: the label that it shows, and its pages. */
export type LabelDialogRecord = DialogPages & { mode: LabelDialogMode };

type DialogCopy = {
  label: Label;
  /** The dialog edits a label; otherwise it adds one. */
  edits: boolean;
  /** The refusal of the name, when the GitHub label rules refuse it. */
  nameError?: string;
};

/** The draft of ciproxy-medium before the save: an Admin raises its free disk. */
const largerDiskDraft: Label = {
  ...labelNamed("ciproxy-medium"),
  freeDiskGb: 40,
};

const dialogs: Record<LabelDialogMode, DialogCopy> = {
  edit: { label: labelNamed("ciproxy-large"), edits: true },
  "no-machine-fits": { label: boatOnlyLabel, edits: false },
  "nothing-fits": { label: nothingFitsLabel, edits: true },
  "mixed-machines": { label: largerDiskDraft, edits: true },
  "refused-name": {
    label: refusedLabel,
    edits: false,
    nameError: `${spaceRefusal} Use ${refusedLabel.name.replaceAll(" ", "-")} instead.`,
  },
  "add-macos": { label: largerMacosLabel, edits: false },
  "edit-macos": { label: macosLabel, edits: true },
  automatic: { label: newLabel, edits: true },
};

/** Cancel, and the save, which opens the save page or acts in place. */
function Footer({ copy, pages }: { copy: DialogCopy; pages: DialogPages }) {
  const save = copy.edits ? "Save label" : "Add label";
  return (
    <>
      {copy.edits ? (
        <span className="dialog-footer-start">
          <Action tone="danger">Delete label</Action>
        </span>
      ) : null}
      <LinkAction to={pages.cancel} tone="ghost">
        Cancel
      </LinkAction>
      {pages.save && !copy.nameError ? (
        <LinkAction to={pages.save} tone="primary">
          {save}
        </LinkAction>
      ) : (
        <Action tone="primary" disabled={copy.nameError !== undefined}>
          {save}
        </Action>
      )}
    </>
  );
}

export function LabelDialog({
  dialog,
  machines,
  boat,
}: {
  dialog: LabelDialogRecord;
  /** The machines of the page, which decide how many jobs of the size fit. */
  machines: readonly Machine[];
  /** The workspace has a Boat account, so the fit checks the Boat sizes. */
  boat: boolean;
}) {
  const copy = dialogs[dialog.mode];
  const { label } = copy;
  return (
    <Dialog
      title={copy.edits ? `Edit ${label.name}` : "Add a label"}
      footer={<Footer copy={copy} pages={dialog} />}
    >
      {copy.edits ? (
        <TextField
          label="Label"
          value={label.name}
          hint="A label keeps its name. To rename it, add a new label, then delete this one."
          readOnly
        />
      ) : (
        <TextField
          label="Label"
          value={label.name}
          hint={
            copy.nameError
              ? undefined
              : "The name that workflows use in runs-on. It cannot change later."
          }
          error={copy.nameError}
        />
      )}
      {label.origin ? <OriginNote origin={label.origin} /> : null}
      <PlatformField platform={label.platform} edits={copy.edits} />
      <div className="stack-tight">
        <div className="field-row">
          <TextField label="vCPU" value={String(label.vcpu)} />
          <TextField label="Memory, GB" value={String(label.memoryGb)} />
          <TextField
            label="Free disk, GB"
            value={String(label.freeDiskGb)}
            hint={`At least ${unbroken(`${minimumFreeDiskGb} GB`)}`}
          />
        </div>
        <p className="caption">
          With the current image, each VM has a disk of{" "}
          {diskText(vmDiskBytes(label))}.
        </p>
      </div>
      <FitNote label={label} machines={machines} boat={boat} />
      <LabelPlaces label={label} />
    </Dialog>
  );
}
