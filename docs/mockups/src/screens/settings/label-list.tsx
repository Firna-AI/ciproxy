// The labels of the organization: a table on desktop and cards on mobile,
// each with its platform and size, where its jobs run now, and its jobs of 30
// days. As in the machine table, the platform and size are a caption under
// the name. Without a Boat account, the labels that fit a machine run on the
// machines only. A macOS label runs on the Macs only, with or without Boat.
// The list shows the Linux labels first, then the macOS labels, each from the
// smallest size to the largest. A label that ciproxy created for a job names
// the job and the day of its removal under its size. Edit opens the dialog
// that the scene of the page names for the label, and is a plain button
// otherwise.

import { Pencil } from "lucide-react";
import type { Viewport } from "@mokly/mokly";

import { Action, LinkAction } from "../../components/actions.tsx";
import {
  DataTable,
  LoadingRows,
  type Column,
} from "../../components/data-table.tsx";
import { DotLabel, Tag } from "../../components/status.tsx";
import { dotJoin, formatCount } from "../../fixtures/format.ts";
import type { Machine } from "../../fixtures/machines.ts";
import { platformName, type Platform } from "../../fixtures/platform.ts";
import {
  placementOf,
  type Label,
  type Placement,
} from "../../fixtures/settings.ts";
import { sizeText } from "../../fixtures/sizes.ts";
import type { DialogPages } from "./dialog-pages.ts";
import { OriginLines } from "./label-origin.tsx";

const columns: readonly Column[] = [
  { key: "label", label: "Label", flex: 3 },
  { key: "where", label: "Where jobs run", flex: 2 },
  { key: "jobs", label: "Jobs, 30 days", width: 120, align: "right" },
  { key: "edit", label: "", width: 90, align: "right" },
];

const placementText: Record<Placement, string> = {
  "machines-then-boat": "Your machines, then Boat",
  "machines-only": "Your machines only",
  "macs-only": "Your Macs only",
  "boat-only": "Boat only",
  waits: "Waits: nothing fits",
};

/** The dialog that Edit of each label opens, by its name, when it has a screen. */
type LabelDialogs = Readonly<Record<string, DialogPages>>;

/** Linux labels come before macOS labels in the list. */
const platformRank: Readonly<Record<Platform, number>> = {
  linux: 0,
  macos: 1,
};

/** Two names by character code, so the order is the same in every locale. */
export function byCharacterCode(a: string, b: string): number {
  if (a === b) return 0;
  return a < b ? -1 : 1;
}

/**
 * The order of the list: by platform, then vCPU, memory, free disk, and
 * name, as "The label list" in docs/protocol/labels.md says.
 */
export function listOrder(a: Label, b: Label): number {
  return (
    platformRank[a.platform] - platformRank[b.platform] ||
    a.vcpu - b.vcpu ||
    a.memoryGb - b.memoryGb ||
    a.freeDiskGb - b.freeDiskGb ||
    byCharacterCode(a.name, b.name)
  );
}

function LabelName({ label }: { label: Label }) {
  return (
    <span className="row">
      <span className="inline-code">{label.name}</span>
      {label.name === "ciproxy" ? <Tag>Default</Tag> : null}
    </span>
  );
}

/** "Linux · 2 vCPU · 8 GB · 20 GB free disk": the platform and the size. */
export function labelText(label: Label): string {
  return dotJoin(platformName[label.platform], sizeText(label));
}

/** The name, the platform and size under it, and the job it came from. */
function LabelCell({ label }: { label: Label }) {
  return (
    <span className="label-cell">
      <LabelName label={label} />
      <span className="caption">{labelText(label)}</span>
      {label.origin ? <OriginLines origin={label.origin} /> : null}
    </span>
  );
}

/** Where the jobs of a label run, and the machines that decide it. */
type Where = { boat: boolean; machines: readonly Machine[] };

function Placed({ label, where }: { label: Label; where: Where }) {
  const placement = placementOf(label, where.boat, where.machines);
  return placement === "waits" ? (
    <DotLabel tone="warn">{placementText.waits}</DotLabel>
  ) : (
    <span>{placementText[placement]}</span>
  );
}

function EditLabel({ dialog }: { dialog?: DialogPages }) {
  return dialog ? (
    <LinkAction to={dialog.screen} size="sm" icon={Pencil}>
      Edit
    </LinkAction>
  ) : (
    <Action size="sm" icon={Pencil}>
      Edit
    </Action>
  );
}

function cell(label: Label, key: string, where: Where, edits: LabelDialogs) {
  switch (key) {
    case "label":
      return <LabelCell label={label} />;
    case "where":
      return <Placed label={label} where={where} />;
    case "jobs":
      return <span className="num">{formatCount(label.jobs)}</span>;
    default:
      return <EditLabel dialog={edits[label.name]} />;
  }
}

export function LabelList({
  viewport,
  labels,
  loading,
  boat,
  machines,
  edits,
}: {
  viewport: Viewport;
  labels: readonly Label[];
  loading: boolean;
  /** The workspace has a Boat account. */
  boat: boolean;
  /** The machines of the moment, which decide where the jobs run. */
  machines: readonly Machine[];
  edits: LabelDialogs;
}) {
  const where: Where = { boat, machines };
  const ordered = [...labels].sort(listOrder);
  if (viewport === "desktop") {
    return (
      <DataTable
        columns={columns}
        rows={loading ? [] : ordered}
        rowKey={(label) => label.name}
        cell={(label, key) => cell(label, key, where, edits)}
        loading={loading}
        loadingRowCount={3}
      />
    );
  }
  if (loading) return <LoadingRows count={3} />;
  return (
    <ul className="label-cards">
      {ordered.map((label) => (
        <li key={label.name} className="label-card">
          <span className="label-card-text">
            <LabelName label={label} />
            <span className="small">{labelText(label)}</span>
            <span className="small">
              <Placed label={label} where={where} />
            </span>
            <span className="caption">
              {formatCount(label.jobs)} jobs in 30 days
            </span>
            {label.origin ? <OriginLines origin={label.origin} /> : null}
          </span>
          <EditLabel dialog={edits[label.name]} />
        </li>
      ))}
    </ul>
  );
}
