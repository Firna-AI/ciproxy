// The one install command that connects a Linux machine or a Mac to the
// workspace, shared by setup and Add machine, and the lines that follow it:
// the wait for the machine, the machine that connected, a machine that cannot
// start VMs, a machine whose disk holds fewer jobs than its slots, and the
// command after Revoke token. The same command installs the agent on every
// platform: Linux x64, Linux arm64, and macOS. The command is one line: the
// install script of get.ciproxy.dev installs the agent, then runs it with the
// arguments after "--", as design call 30 says. A machine that connected gets
// its first job image before it takes a job. Every page that shows such a
// machine says so, and no text promises a time, because a slow link makes the
// download long.

import type { ReactNode } from "react";
import { CircleCheck } from "lucide-react";

import { dotJoin, unbroken } from "../fixtures/format.ts";
import {
  hardwareSize,
  jobDiskBytes,
  linuxMinimum,
  machineSlots,
  type Hardware,
} from "../fixtures/hardware.ts";
import {
  macosVmLimit,
  minimumMacos,
  platformName,
  type Platform,
} from "../fixtures/platform.ts";
import { defaultLabelJobs, defaultLabelOf } from "../fixtures/settings.ts";
import { diskText, vmDiskBytes } from "../fixtures/vm-disk.ts";
import { Action, LinkAction } from "./actions.tsx";
import { Busy, Notice } from "./feedback.tsx";
import { CodeBlock } from "./figures.tsx";
import type { CataloguePath } from "./paths.ts";
import "./install-command.css";

/** The command up to its token, the same in the dashboard and the docs. */
const commandStart =
  "curl -fsSL https://get.ciproxy.dev | sudo sh -s -- install --token";

export const installCommand = `${commandStart} cpx_8Hq2Lw7Xr4Tz`;

/**
 * The command as a docs page shows it. A docs page cannot know the token of
 * a workspace, so a placeholder takes its place.
 */
export const docsInstallCommand = `${commandStart} <install token>`;

export function InstallCommand({
  revokeTo,
}: {
  /** The page after Revoke token, where the catalogue has one. */
  revokeTo?: CataloguePath;
}) {
  return (
    <div className="stack-tight">
      <CodeBlock label="On the machine" lines={[installCommand]} />
      <div className="install-note">
        <p className="caption">
          The token adds any number of machines for one hour. A Linux machine
          needs x64 or arm64 Linux with systemd, {unbroken("cgroup v2")}, and
          KVM, on Debian, Ubuntu, Fedora, RHEL, CentOS Stream, Rocky Linux,
          AlmaLinux, openSUSE, Arch Linux, or {unbroken("64-bit")} Raspberry Pi
          OS. It also needs {unbroken(`${linuxMinimum.cores} cores`)},{" "}
          {unbroken(`${linuxMinimum.memoryGb} GB`)} of memory, and{" "}
          {unbroken(`${linuxMinimum.diskGb} GB`)} of disk or more. A Mac needs
          Apple Silicon, {unbroken(minimumMacos)} or later, {unbroken("16 GB")}{" "}
          of memory, and about {unbroken("176 GB")} of free disk.
        </p>
        {revokeTo ? (
          <LinkAction to={revokeTo} size="sm" tone="ghost">
            Revoke token
          </LinkAction>
        ) : (
          <Action size="sm" tone="ghost">
            Revoke token
          </Action>
        )}
      </div>
    </div>
  );
}

/** The command after Revoke token: its token adds no more machines. */
export function RevokedCommand({ next }: { next: CataloguePath }) {
  return (
    <Notice
      tone="info"
      title="Token revoked"
      actions={
        <LinkAction to={next} tone="primary" size="sm">
          Create a new command
        </LinkAction>
      }
    >
      The install command adds no more machines. The machines that joined with
      it stay connected.
    </Notice>
  );
}

export function WaitingLine({ children }: { children: string }) {
  return (
    <div className="waiting-line">
      <Busy />
      <span>{children}</span>
    </div>
  );
}

/**
 * The jobs that a machine runs, for a platform whose machines the reader
 * could take for Linux x64 machines, or null.
 */
function platformJobs(platform: Platform): string | null {
  switch (platform) {
    case "linux-x64":
      return null;
    case "linux-arm64":
      return `It runs the jobs of ${platformName[platform]} labels.`;
    case "macos":
      return `It runs the jobs of macOS labels, at most ${macosVmLimit} at a time.`;
  }
}

/**
 * A machine that the agent just connected, with what it reported. While it
 * gets its first job image, a line under the facts says so.
 */
export function ConnectedMachine({
  name,
  hardware,
  preparing = false,
}: {
  name: string;
  hardware: Hardware;
  /** The machine gets its first job image, so it takes no job yet. */
  preparing?: boolean;
}) {
  const { bySlots, atOnce } = defaultLabelJobs(hardware);
  const mac = hardware.platform === "macos";
  const slots = machineSlots(hardware);
  const jobs = platformJobs(hardware.platform);
  return (
    <div className="connected-machine">
      <CircleCheck size={18} className="icon-ok" />
      <div className="stack-tight">
        <p className="connected-title">
          <span className="mono">{name}</span> connected
        </p>
        <p className="caption">
          {dotJoin(
            hardwareSize(hardware),
            unbroken(mac ? "Virtualization ready" : "KVM ready"),
            unbroken(`${slots} ${slots === 1 ? "slot" : "slots"}`),
          )}
        </p>
        {jobs ? <p className="caption">{jobs}</p> : null}
        {!mac && atOnce < bySlots ? (
          <p className="caption">
            Its disk holds {atOnce} jobs of{" "}
            {defaultLabelOf(hardware.platform).name} at a time.
          </p>
        ) : null}
        {preparing ? (
          <div className="image-line">
            <Busy size={14} />
            <span>
              Getting the job image. Jobs start on it when it is ready.
            </span>
          </div>
        ) : null}
      </div>
    </div>
  );
}

/** The notice of a machine that gets its first job image. */
export function ImageNotice({
  name,
  children,
}: {
  name: string;
  /** When jobs start, and where they run until then. */
  children: ReactNode;
}) {
  return (
    <Notice tone="info" title={`${name} is getting the job image`}>
      {children}
    </Notice>
  );
}

/**
 * A machine whose disk holds fewer jobs of the default label of its platform
 * than its slots, such as the label ciproxy: each running job holds its VM
 * disk, the image with the free disk of its size, after the VM images and
 * the host reserve.
 */
export function DiskLimitNotice({
  name,
  hardware,
}: {
  name: string;
  hardware: Hardware;
}) {
  const label = defaultLabelOf(hardware.platform);
  const { atOnce } = defaultLabelJobs(hardware);
  return (
    <Notice
      tone="warning"
      title={`Disk limits ${name} to ${atOnce} jobs of ${label.name} at a time`}
    >
      With the current image, a job of {label.name} holds{" "}
      {diskText(vmDiskBytes(label))} of disk. The machine has{" "}
      {diskText(jobDiskBytes(hardware))} for jobs after the VM images and the
      host reserve. Add disk to run more jobs at once.
    </Notice>
  );
}

/**
 * A machine that connected but cannot start VMs: it gets no slots until it
 * can. A Linux machine needs KVM. A Mac needs a macOS that is not older than
 * the macOS of the job image, because a macOS VM cannot run a newer macOS
 * than its host.
 */
export function NoVirtualizationNotice({
  name,
  mac = false,
  actions,
}: {
  name: string;
  /** The machine is a Mac whose macOS is older than the job image. */
  mac?: boolean;
  actions?: ReactNode;
}) {
  return (
    <Notice tone="danger" title={`${name} cannot start VMs`} actions={actions}>
      {mac
        ? `Its macOS is older than the macOS of the job image. Update the Mac to ${minimumMacos} or later, then run the command again.`
        : "ciproxy runs each job in its own VM, which needs KVM. Turn on virtualization for this machine, then run the command again."}
    </Notice>
  );
}
