// The prefix rules of the New labels section: a table on desktop and cards on
// mobile. Each rule shows its prefix and its template label, with the
// platform and the size that new labels copy. A rule whose template label was
// deleted marks it Deleted and says what new labels get: the saved platform
// and size of the deleted label. A whole row opens the dialog of its rule, so
// the row has no Edit button. A row whose dialog has no screen over the same
// page keeps the same look, with the chevron, without the link. The rules
// sort by prefix, so ciproxy comes first; the order does not decide which
// rule applies.

import { ChevronRight } from "lucide-react";
import { MockLink, type Viewport } from "@mokly/mokly";

import { DataTable, type Column } from "../../components/data-table.tsx";
import type { CataloguePath } from "../../components/paths.ts";
import { Tag } from "../../components/status.tsx";
import type { PrefixRule } from "../../fixtures/label-rules.ts";
import type { DialogPages } from "./dialog-pages.ts";
import { byCharacterCode, labelText } from "./label-list.tsx";

const columns: readonly Column[] = [
  { key: "prefix", label: "Prefix", flex: 2 },
  { key: "template", label: "Template", flex: 3 },
  { key: "open", label: "", width: 48, align: "right" },
];

/** The dialog that the row of each prefix opens, when it has a screen. */
export type RuleDialogs = Readonly<Record<string, DialogPages>>;

/**
 * What a new label gets from a deleted template, for the captions of the
 * section and the rule dialog: the saved platform and size, and the places of
 * a new label of that platform, because a deleted label allows no place.
 */
export const fromDeletedTemplate =
  "From a deleted template, a new label gets the saved platform and size. Its jobs run where the jobs of a new label of that platform run.";

function editName(rule: PrefixRule): string {
  return `Edit the rule ${rule.prefix}`;
}

/** The template label, and the platform and the size that new labels get. */
function TemplateCell({ rule }: { rule: PrefixRule }) {
  const text = labelText(rule.template);
  return (
    <span className="label-cell">
      <span className="row">
        <span className="inline-code">{rule.template.name}</span>
        {rule.templateDeleted ? <Tag>Deleted</Tag> : null}
      </span>
      <span className="caption">
        {rule.templateDeleted ? `New labels get ${text}` : text}
      </span>
    </span>
  );
}

/** The prefix; on desktop its link covers the whole row. */
function PrefixCell({ rule, to }: { rule: PrefixRule; to?: CataloguePath }) {
  const prefix = <span className="inline-code">{rule.prefix}</span>;
  if (!to) return prefix;
  return (
    <MockLink to={to} className="rule-link" aria-label={editName(rule)}>
      {prefix}
    </MockLink>
  );
}

function cell(rule: PrefixRule, key: string, dialogs: RuleDialogs) {
  switch (key) {
    case "prefix":
      return <PrefixCell rule={rule} to={dialogs[rule.prefix]?.screen} />;
    case "template":
      return <TemplateCell rule={rule} />;
    default:
      return <ChevronRight size={16} className="icon-muted" />;
  }
}

/** A rule as a card on mobile: the whole card opens its dialog. */
function RuleCard({ rule, to }: { rule: PrefixRule; to?: CataloguePath }) {
  const body = (
    <>
      <span className="rule-facts">
        <span className="caption">Prefix</span>
        <span>
          <span className="inline-code">{rule.prefix}</span>
        </span>
        <span className="caption">Template</span>
        <TemplateCell rule={rule} />
      </span>
      <ChevronRight size={16} className="icon-muted" />
    </>
  );
  return to ? (
    <MockLink to={to} className="rule-card">
      {body}
    </MockLink>
  ) : (
    <span className="rule-card">{body}</span>
  );
}

export function RuleList({
  viewport,
  rules,
  dialogs,
}: {
  viewport: Viewport;
  rules: readonly PrefixRule[];
  dialogs: RuleDialogs;
}) {
  const ordered = [...rules].sort((a, b) =>
    byCharacterCode(a.prefix, b.prefix),
  );
  if (viewport === "desktop") {
    return (
      <div className="rule-table">
        <DataTable
          columns={columns}
          rows={ordered}
          rowKey={(rule) => rule.prefix}
          cell={(rule, key) => cell(rule, key, dialogs)}
        />
      </div>
    );
  }
  return (
    <ul className="rule-cards">
      {ordered.map((rule) => (
        <li key={rule.prefix}>
          <RuleCard rule={rule} to={dialogs[rule.prefix]?.screen} />
        </li>
      ))}
    </ul>
  );
}
