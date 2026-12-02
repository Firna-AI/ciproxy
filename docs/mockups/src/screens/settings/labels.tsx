// Labels and their sizes. A workflow picks a label in runs-on; each label
// starts a VM of its size on an own machine, or on Boat. Under the labels,
// the New labels section holds the switch and the prefix rules of labels from
// jobs. Each state shows its scene of labels-scenes.tsx: the labels, the
// banner, the dialog over the page, and the dialog that each control opens.
// With a Mac among the machines, the caption gives the limit of job VMs on a
// Mac.

import { Plus } from "lucide-react";
import type { Viewport } from "@mokly/mokly";

import { Action, LinkAction } from "../../components/actions.tsx";
import { ReadFailure } from "../../components/feedback.tsx";
import { Panel } from "../../components/page.tsx";
import { paths } from "../../components/paths.ts";
import { slotSize } from "../../fixtures/hardware.ts";
import { macosVmLimit } from "../../fixtures/platform.ts";
import { sizePhrase } from "../../fixtures/sizes.ts";
import type { DialogPages } from "./dialog-pages.ts";
import { LabelList } from "./label-list.tsx";
import { labelsScene, type LabelsState } from "./labels-scenes.tsx";
import { NewLabelsPanel } from "./new-labels.tsx";
import { SettingsFrame } from "./settings-frame.tsx";

function AddLabel({ dialog }: { dialog?: DialogPages }) {
  return dialog ? (
    <LinkAction to={dialog.screen} size="sm" icon={Plus}>
      Add label
    </LinkAction>
  ) : (
    <Action size="sm" icon={Plus}>
      Add label
    </Action>
  );
}

export function LabelsScreen({
  viewport,
  state,
}: {
  viewport: Viewport;
  state: LabelsState;
}) {
  const scene = labelsScene(state);
  const loading = state === "loading";
  const macs = scene.machines.some(
    (machine) => machine.hardware.platform === "macos",
  );
  return (
    <SettingsFrame
      viewport={viewport}
      active={paths.settings}
      openRequests={scene.openRequests}
      banner={scene.banner}
      overlay={scene.overlay}
    >
      {state === "error" ? (
        <Panel>
          <ReadFailure subject="settings" retry={paths.settings} />
        </Panel>
      ) : (
        <>
          <p className="small muted settings-intro">
            A workflow picks a label in{" "}
            <span className="inline-code">runs-on</span>. Each label starts a
            fresh VM of its platform and size, on your machines first and on
            Boat when they are busy. Jobs of a macOS label run on your Macs
            only.
          </p>
          <Panel
            title="Labels"
            flush
            action={<AddLabel dialog={scene.addLabel} />}
          >
            <LabelList
              viewport={viewport}
              labels={scene.labels}
              loading={loading}
              boat={scene.boat}
              machines={scene.machines}
              edits={scene.edits}
            />
          </Panel>
          <p className="caption">
            A slot on your machines is {sizePhrase(slotSize)}. A larger size
            takes several slots. Each running job also holds disk for the image
            and its free disk.
            {macs
              ? ` A Mac runs at most ${macosVmLimit} job VMs at a time.`
              : null}
          </p>
          <NewLabelsPanel
            viewport={viewport}
            scene={scene.newLabels}
            loading={loading}
          />
        </>
      )}
    </SettingsFrame>
  );
}
