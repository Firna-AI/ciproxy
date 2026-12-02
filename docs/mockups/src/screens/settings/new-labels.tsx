// The New labels section of the Labels tab: the switch "Create labels from
// jobs" and the prefix rules. While the switch is on, a job that asks for a
// missing label that starts with ciproxy gets it, as a copy of the template of
// the rule with the longest prefix that the name starts with. While it is
// off, Jobs names such a label, and ciproxy creates none. Add rule and each
// rule row open the rule dialog. The caption under the section says what a
// new label copies, also from a deleted template when a rule has one, and that
// ciproxy removes it after 30 days without a job.

import { Plus } from "lucide-react";
import type { Viewport } from "@mokly/mokly";
import { Switch } from "@firna/ui/switch";

import { Action, LinkAction, noop } from "../../components/actions.tsx";
import { LoadingRows } from "../../components/data-table.tsx";
import { Panel } from "../../components/page.tsx";
import type { CataloguePath } from "../../components/paths.ts";
import { removalDays, type PrefixRule } from "../../fixtures/label-rules.ts";
import { fromDeletedTemplate, RuleList, type RuleLinks } from "./rule-list.tsx";
import "./new-labels.css";

/** The New labels section of one state of the Labels tab. */
export type NewLabelsScene = {
  rules: readonly PrefixRule[];
  /** The switch "Create labels from jobs" is on. */
  on: boolean;
  /** The add dialog that Add rule opens, when it has a screen. */
  add?: CataloguePath;
  links: RuleLinks;
};

const switchLabel = "Create labels from jobs";

function AddRule({ to }: { to?: CataloguePath }) {
  return to ? (
    <LinkAction to={to} size="sm" icon={Plus}>
      Add rule
    </LinkAction>
  ) : (
    <Action size="sm" icon={Plus}>
      Add rule
    </Action>
  );
}

function SwitchRow({ on }: { on: boolean }) {
  return (
    <div className="toggle-row rule-switch">
      <span className="stack-tight">
        <span className="strong">{switchLabel}</span>
        <span className="caption">
          When a job asks for a missing label that starts with{" "}
          <span className="inline-code">ciproxy</span>, ciproxy adds it.
        </span>
      </span>
      <Switch
        value={on}
        onValueChange={noop}
        accessibilityLabel={switchLabel}
      />
    </div>
  );
}

export function NewLabelsPanel({
  viewport,
  scene,
  loading,
}: {
  viewport: Viewport;
  scene: NewLabelsScene;
  loading: boolean;
}) {
  const deleted = scene.rules.some((rule) => rule.templateDeleted);
  return (
    <>
      <Panel title="New labels" flush action={<AddRule to={scene.add} />}>
        {loading ? (
          <LoadingRows count={2} />
        ) : (
          <>
            <SwitchRow on={scene.on} />
            <RuleList
              viewport={viewport}
              rules={scene.rules}
              links={scene.links}
            />
          </>
        )}
      </Panel>
      <p className="caption">
        A new label copies the template of the longest prefix that its name
        starts with: the platform, the size, and where its jobs run.{" "}
        {deleted ? `${fromDeletedTemplate} ` : null}ciproxy removes a label that
        it added after {removalDays} days without a job, and adds it again when
        a job asks for it.
      </p>
    </>
  );
}
