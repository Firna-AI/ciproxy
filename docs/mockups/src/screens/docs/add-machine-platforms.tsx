// The parts of the guide Add a machine (add-machine-guide.tsx) that say what
// each platform needs: a Linux machine, x64 or arm64, an arm64 machine such
// as a Raspberry Pi 5, and a Mac. The same command connects each of them. An
// arm64 machine runs the jobs of Linux arm64 labels, which never run on Boat,
// and the guide advises an SSD, not a microSD card. Its disk minimum is the
// minimum of an x64 machine until the image build measures the arm64 image.

import { unbroken } from "../../fixtures/format.ts";
import { linuxMinimum, machineSlots } from "../../fixtures/hardware.ts";
import { pi5, pi5EightGb } from "../../fixtures/arm64-machines.ts";
import { macMini } from "../../fixtures/macs.ts";
import { macosVmLimit, minimumMacos } from "../../fixtures/platform.ts";
import { arm64Label } from "../../fixtures/platform-labels.ts";
import { DocsH2 } from "./docs-parts.tsx";

const network = (
  <li>
    Outbound HTTPS to ciproxy, to GitHub, and to{" "}
    <span className="inline-code">get.ciproxy.dev</span>. The machine opens no
    inbound port.
  </li>
);

export function LinuxNeeds() {
  return (
    <ul className="docs-list">
      <li>
        x64 or arm64 Linux with systemd, {unbroken("cgroup v2")}, and KVM.
      </li>
      <li>
        A supported distribution: Debian, Ubuntu, Fedora, RHEL, CentOS Stream,
        Rocky Linux, AlmaLinux, openSUSE, Arch Linux, or {unbroken("64-bit")}{" "}
        Raspberry Pi OS.
      </li>
      <li>
        {unbroken(`${linuxMinimum.cores} cores`)},{" "}
        {unbroken(`${linuxMinimum.memoryGb} GB`)} of memory, and{" "}
        {unbroken(`${linuxMinimum.diskGb} GB`)} of disk or more.
      </li>
      {network}
    </ul>
  );
}

export function Arm64Section() {
  const slots = machineSlots(pi5);
  return (
    <>
      <DocsH2 id="add-an-arm64-machine">Add an arm64 machine</DocsH2>
      <p>
        An arm64 machine, such as a Raspberry Pi 5, runs the jobs of Linux arm64
        labels, each in a fresh VM with the tools of the GitHub runner image for{" "}
        <span className="inline-code">ubuntu-24.04-arm</span>. It needs what
        every Linux machine needs. On a Raspberry Pi:
      </p>
      <ul className="docs-list">
        <li>
          Install {unbroken("64-bit")} Raspberry Pi OS or Ubuntu. The agent does
          not run on a 32-bit system.
        </li>
        <li>
          Use a Raspberry Pi 5 with {unbroken(`${pi5.memoryGb} GB`)}. It has
          room for {slots} slot, so it runs {slots} job of{" "}
          <span className="inline-code">{arm64Label.name}</span> at a time. A
          Raspberry Pi with {unbroken(`${pi5EightGb.memoryGb} GB`)} has no room
          for a slot.
        </li>
        <li>
          Use an SSD for its disk, such as an NVMe SSD on the M.2 HAT+, in place
          of a microSD card.
        </li>
      </ul>
      <p>
        Jobs of a Linux arm64 label never run on Boat, because Boat runs x64
        jobs only. They wait for a free arm64 machine. An arm64 machine counts
        as one machine of your plan, as an x64 machine does. Run the same
        install command on it.
      </p>
    </>
  );
}

function MacNeeds() {
  return (
    <ul className="docs-list">
      <li>A Mac with Apple Silicon, M1 or later.</li>
      <li>
        {unbroken(minimumMacos)} or later. A macOS VM cannot run a newer macOS
        than its Mac, so the Mac needs the macOS of the job image.
      </li>
      <li>
        {unbroken("16 GB")} of memory, and about {unbroken("176 GB")} of free
        disk for the macOS image and the jobs.
      </li>
      <li>
        Outbound HTTPS to ciproxy, to GitHub, to{" "}
        <span className="inline-code">get.ciproxy.dev</span>, and to{" "}
        <span className="inline-code">
          785233830ca9dfa2eb7c3561dd52f675.r2.cloudflarestorage.com
        </span>
        , which serves the macOS image. The Mac opens no inbound port.
      </li>
    </ul>
  );
}

export function MacSection() {
  return (
    <>
      <DocsH2 id="add-a-mac">Add a Mac</DocsH2>
      <p>
        A Mac runs the jobs of macOS labels, each in a fresh macOS VM with
        Xcode. A Mac needs:
      </p>
      <MacNeeds />
      <p>
        A Mac uses the same slots as a Linux machine, but it runs at most{" "}
        {macosVmLimit} jobs at a time, because Apple allows at most{" "}
        {macosVmLimit} macOS VMs on one Mac. A Mac with{" "}
        {unbroken(`${macMini.memoryGb} GB`)} of memory has room for{" "}
        {machineSlots(macMini)} slot, so it runs {machineSlots(macMini)} job at
        a time. Jobs of a macOS label never run on Boat. They wait for a free
        Mac. A Mac counts as one machine of your plan, as a Linux machine does.
      </p>
      <p>
        Run the same install command in Terminal on the Mac. The agent runs as a
        launchd service.
      </p>
    </>
  );
}
