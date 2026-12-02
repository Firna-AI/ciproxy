// The dialog that adds a prefix rule or edits one: the prefix, and the
// template label, which the picker offers from the labels of the workspace.
// Every prefix starts with ciproxy, so the add dialog refuses a prefix that
// does not, and Add rule waits for one that does. The rules ciproxy and
// ciproxy-macos keep their prefix and stay, so their dialog shows the prefix
// with a lock and has no Remove rule. A rule that an Admin added can change
// its prefix and can be removed. The hint of the template gives the platform
// and the size that new labels get. A rule keeps a template label that was
// deleted: the picker shows it as the current choice, marked Deleted, beside
// the labels of the workspace, and the hint gives its saved platform and size.
// The caption then says where the jobs of a label from it run.

import { DropdownSelector } from "@firna/ui/dropdown";

import { Action, LinkAction, noop } from "../../components/actions.tsx";
import { Dialog } from "../../components/dialog.tsx";
import { TextField } from "../../components/fields.tsx";
import { paths, type CataloguePath } from "../../components/paths.ts";
import {
  automaticLabels,
  ciproxyRule,
  deletedTemplateRule,
  largeRule,
  type PrefixRule,
} from "../../fixtures/label-rules.ts";
import { labelNamed, labels, type Label } from "../../fixtures/settings.ts";
import { labelText, listOrder } from "./label-list.tsx";
import { fromDeletedTemplate } from "./rule-list.tsx";

export type RuleDialogMode =
  "add" | "prefix-refused" | "edit-starting" | "edit" | "edit-deleted";

type RuleCopy = {
  /** The rule as the dialog shows it, before the save. */
  rule: PrefixRule;
  /** The dialog edits a rule; otherwise it adds one. */
  edits: boolean;
  /** The list behind the dialog, where Cancel and the save return. */
  list: CataloguePath;
  /** The labels of the workspace, which the template picker offers. */
  labels: readonly Label[];
  /** The refusal of a prefix that does not start with ciproxy. */
  prefixError?: string;
};

/** Cal Moore types e2e for the jobs of E2E, without ciproxy in front. */
const e2eDraft: PrefixRule = {
  prefix: "e2e",
  template: labelNamed("ciproxy-large"),
};

const dialogs: Record<RuleDialogMode, RuleCopy> = {
  add: { rule: largeRule, edits: false, list: paths.settings, labels },
  "prefix-refused": {
    rule: e2eDraft,
    edits: false,
    list: paths.settings,
    labels,
    prefixError: `Every prefix starts with ciproxy. Use ciproxy-${e2eDraft.prefix} instead.`,
  },
  "edit-starting": {
    rule: ciproxyRule,
    edits: true,
    list: paths.settings,
    labels,
  },
  edit: {
    rule: largeRule,
    edits: true,
    list: paths.automaticLabels,
    labels: [...labels, ...automaticLabels],
  },
  "edit-deleted": {
    rule: deletedTemplateRule,
    edits: true,
    list: paths.deletedTemplate,
    labels,
  },
};

/** The choices of the picker: a deleted template stays the current choice. */
function templateOptions(copy: RuleCopy) {
  const active = [...copy.labels].sort(listOrder).map((label) => ({
    value: label.name,
    label: label.name,
    secondary: labelText(label),
  }));
  const { rule } = copy;
  if (!rule.templateDeleted) return active;
  const deleted = { value: rule.template.name, label: rule.template.name };
  return [{ ...deleted, secondary: "Deleted" }, ...active];
}

/** The platform and the size that new labels get, and a deleted template. */
function templateHint(rule: PrefixRule): string {
  const text = labelText(rule.template);
  return rule.templateDeleted ? `Deleted. New labels get ${text}.` : text;
}

function PrefixField({ copy }: { copy: RuleCopy }) {
  const { rule } = copy;
  if (rule.starting) {
    return (
      <TextField
        label="Prefix"
        value={rule.prefix}
        hint="This rule keeps its prefix. You can change its template."
        readOnly
      />
    );
  }
  return (
    <TextField
      label="Prefix"
      value={rule.prefix}
      hint={
        copy.prefixError
          ? undefined
          : "A new label whose name starts with this prefix copies the template."
      }
      error={copy.prefixError}
    />
  );
}

function TemplateField({ copy }: { copy: RuleCopy }) {
  return (
    <DropdownSelector
      variant="field"
      label="Template"
      options={templateOptions(copy)}
      value={copy.rule.template.name}
      onValueChange={noop}
      hint={templateHint(copy.rule)}
    />
  );
}

function Footer({ copy }: { copy: RuleCopy }) {
  return (
    <>
      {copy.edits && !copy.rule.starting ? (
        <span className="dialog-footer-start">
          <Action tone="danger">Remove rule</Action>
        </span>
      ) : null}
      <LinkAction to={copy.list} tone="ghost">
        Cancel
      </LinkAction>
      {copy.prefixError ? (
        <Action tone="primary" disabled>
          Add rule
        </Action>
      ) : (
        <LinkAction to={copy.list} tone="primary">
          {copy.edits ? "Save rule" : "Add rule"}
        </LinkAction>
      )}
    </>
  );
}

export function RuleDialog({ mode }: { mode: RuleDialogMode }) {
  const copy = dialogs[mode];
  return (
    <Dialog
      title={copy.edits ? `Edit the rule ${copy.rule.prefix}` : "Add a rule"}
      footer={<Footer copy={copy} />}
    >
      <PrefixField copy={copy} />
      <TemplateField copy={copy} />
      <p className="caption">
        {copy.rule.templateDeleted
          ? fromDeletedTemplate
          : "A new label copies all the settings of the template: its platform, its size, and where its jobs run."}{" "}
        When a name starts with more than one prefix, the longest prefix wins.
      </p>
    </Dialog>
  );
}
