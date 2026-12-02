// The sections of the reference page of labels that hold the labels of the
// platforms beside Linux x64 (labels-reference.tsx): Linux arm64 labels and
// macOS labels. Boat runs Linux x64 jobs only, so the jobs of both wait for a
// free machine of their platform. An arm64 machine, such as a Raspberry Pi 5,
// and a Mac use the slot rule of every machine, and a Mac runs at most 2 job
// VMs at a time. ciproxy-arm64-medium takes 2 slots, so it fits no Raspberry
// Pi, and the page says which label a Pi runs.

import { unbroken } from "../../fixtures/format.ts";
import { machineSlots, slotsFor } from "../../fixtures/hardware.ts";
import { pi5 } from "../../fixtures/arm64-machines.ts";
import { macStudio } from "../../fixtures/macs.ts";
import { macosVmLimit } from "../../fixtures/platform.ts";
import {
  arm64Label,
  arm64MediumLabel,
  macosLabel,
} from "../../fixtures/platform-labels.ts";
import { DocsH2 } from "./docs-parts.tsx";

function Code({ children }: { children: string }) {
  return <span className="inline-code">{children}</span>;
}

export function Arm64LabelsSection() {
  const slots = machineSlots(pi5);
  return (
    <>
      <DocsH2 id="arm64-labels">Linux arm64 labels</DocsH2>
      <p>
        A job of a Linux arm64 label, such as <Code>{arm64Label.name}</Code>,
        runs in a fresh VM on one of your arm64 machines, such as a Raspberry Pi
        5. The image holds the tools of the GitHub runner image for{" "}
        <Code>ubuntu-24.04-arm</Code>.
      </p>
      <ul className="docs-list">
        <li>
          A Linux arm64 label runs on your arm64 machines only. Its jobs wait
          for a free arm64 machine, because Boat runs x64 jobs only.
        </li>
        <li>
          An arm64 machine uses the same slots as an x64 machine. A Raspberry Pi
          5 with {unbroken(`${pi5.threads} threads`)} and{" "}
          {unbroken(`${pi5.memoryGb} GB`)} has{" "}
          {unbroken(`${slots} ${slots === 1 ? "slot" : "slots"}`)}, so it runs{" "}
          {slots === 1 ? "1 job" : `${slots} jobs`} of{" "}
          <Code>{arm64Label.name}</Code> at a time.
        </li>
        <li>
          On a Raspberry Pi, use <Code>{arm64Label.name}</Code>. A job of{" "}
          <Code>{arm64MediumLabel.name}</Code> takes{" "}
          {slotsFor(arm64MediumLabel)} slots, so it needs a larger arm64
          machine.
        </li>
        <li>
          A Linux x64 label never runs on an arm64 machine, and a Linux arm64
          label never runs on an x64 machine.
        </li>
      </ul>
    </>
  );
}

export function MacosLabelsSection() {
  return (
    <>
      <DocsH2 id="macos-labels">macOS labels</DocsH2>
      <p>
        A job of a macOS label, such as <Code>{macosLabel.name}</Code>, runs in
        a fresh macOS VM on one of your Macs. The image holds Xcode and the
        tools of the GitHub runner image for <Code>macos-latest</Code>.
      </p>
      <ul className="docs-list">
        <li>
          A macOS label runs on your Macs only. Its jobs never run on Boat, so
          they wait for a free Mac.
        </li>
        <li>
          A Mac uses the same slots as a Linux machine, but it runs at most{" "}
          {macosVmLimit} job VMs at a time, because Apple allows at most{" "}
          {macosVmLimit} macOS VMs on one Mac. A Mac Studio with{" "}
          {unbroken(`${macStudio.threads} cores`)} and{" "}
          {unbroken(`${macStudio.memoryGb} GB`)} has{" "}
          {unbroken(`${machineSlots(macStudio)} slots`)}, and it runs{" "}
          {macosVmLimit} jobs at a time.
        </li>
        <li>
          A Linux label never runs on a Mac, and a macOS label never runs on a
          Linux machine.
        </li>
      </ul>
    </>
  );
}
