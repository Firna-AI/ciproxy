// The quickstart, ciproxy.dev/docs/quickstart: what a team needs, then five
// steps from sign-in to the first job on an own machine. The code blocks are
// the install command of Setup, with a placeholder for the token, and the
// one-line workflow change. A job for an arm64 machine names ciproxy-arm64,
// because the jobs of ciproxy run on x64 machines and Boat only. A new
// machine first downloads the job image, so no step promises that the first
// job starts at once, and no text promises a time.

import type { Viewport } from "@mokly/mokly";

import { TextLink } from "../../components/actions.tsx";
import { Notice } from "../../components/feedback.tsx";
import { CodeBlock } from "../../components/figures.tsx";
import { docsInstallCommand } from "../../components/install-command.tsx";
import { paths } from "../../components/paths.ts";
import { unbroken } from "../../fixtures/format.ts";
import { linuxMinimum } from "../../fixtures/hardware.ts";
import { arm64Label } from "../../fixtures/platform-labels.ts";
import { jobSteps, runsOnDiff, workflowFile } from "../../fixtures/workflow.ts";
import { DocsShell, type TocItem } from "./docs-shell.tsx";
import {
  CardGrid,
  DocsH2,
  DocsTitle,
  LinkCard,
  Step,
  Steps,
} from "./docs-parts.tsx";

const toc: readonly TocItem[] = [
  { id: "before-you-start", label: "Before you start" },
  { id: "set-up", label: "Set up ciproxy" },
  {
    id: "sign-in",
    label: "Sign in and install the GitHub App",
    nested: true,
  },
  { id: "add-a-machine", label: "Add a machine", nested: true },
  { id: "connect-boat", label: "Connect Boat", nested: true },
  { id: "change-runs-on", label: "Change runs-on", nested: true },
  { id: "push", label: "Push the change", nested: true },
  { id: "next-steps", label: "Next steps" },
];

export function QuickstartScreen({ viewport }: { viewport: Viewport }) {
  return (
    <DocsShell viewport={viewport} page={paths.quickstart} toc={toc}>
      <DocsTitle
        title="Quickstart"
        lead="Run your first GitHub Actions job on your own machine."
      />
      <div className="docs-flow">
        <DocsH2 id="before-you-start">Before you start</DocsH2>
        <Notice tone="info" title="You need">
          A GitHub organization with private repositories, and an x64 Linux
          machine with systemd, {unbroken("cgroup v2")}, KVM,{" "}
          {unbroken(`${linuxMinimum.cores} cores`)},{" "}
          {unbroken(`${linuxMinimum.memoryGb} GB`)} of memory, and{" "}
          {unbroken(`${linuxMinimum.diskGb} GB`)} of disk or more. For Linux
          arm64 jobs, you need an arm64 Linux machine, such as a Raspberry Pi 5
          with {unbroken(`${linuxMinimum.memoryGb} GB`)}. For macOS jobs, you
          need a Mac with Apple Silicon.{" "}
          <TextLink
            to={paths.addMachineGuide}
            fragment="what-the-machine-needs"
          >
            Add a machine
          </TextLink>{" "}
          lists the supported distributions.
        </Notice>
        <DocsH2 id="set-up">Set up ciproxy</DocsH2>
        <Steps>
          <Step id="sign-in" title="Sign in and install the GitHub App">
            <p>
              <TextLink to={paths.signIn}>Sign in to ciproxy</TextLink> with
              GitHub. Then install the ciproxy GitHub App on your organization,
              and pick the repositories that may use it. If you are not an owner
              of the organization, GitHub sends your request to its owners.
            </p>
            <p>
              The person who installs the App becomes the first Admin of the new
              workspace. When an owner approves the request of a member, the
              member who asked becomes the first Admin.
            </p>
          </Step>
          <Step id="add-a-machine" title="Add a machine">
            <p>
              In ciproxy, Setup shows the install command. You also find it in{" "}
              <strong>Machines</strong>, under <strong>Add machine</strong>. Run
              the command on your Linux machine or Mac:
            </p>
            <CodeBlock label="Terminal" lines={[docsInstallCommand]} />
            <p>
              The command holds a token for your workspace, which works for one
              hour. When the machine connects, ciproxy shows it with its slots.
              A new machine first downloads the job image and takes jobs when it
              is ready.
            </p>
          </Step>
          <Step id="connect-boat" title="Connect Boat">
            <p>
              To start jobs on Boat when your machines are full, connect your
              Boat account in Setup, or in <strong>Settings</strong> under{" "}
              <strong>Overflow</strong>. Give an API key of your Boat account
              and a monthly spend limit. You can connect Boat later.
            </p>
          </Step>
          <Step id="change-runs-on" title="Change runs-on">
            <p>
              In a workflow file, change the{" "}
              <span className="inline-code">runs-on</span> line of a job:
            </p>
            <CodeBlock
              label={workflowFile}
              lines={[...runsOnDiff, ...jobSteps]}
            />
            <p>
              For a job on an arm64 machine, such as a Raspberry Pi, write{" "}
              <span className="inline-code">{arm64Label.name}</span> in place of{" "}
              <span className="inline-code">ciproxy</span>.
            </p>
          </Step>
          <Step id="push" title="Push the change">
            <p>
              Push to GitHub. <strong>Jobs</strong> in ciproxy shows where the
              job ran, and how long it waited.
            </p>
          </Step>
        </Steps>
        <DocsH2 id="next-steps">Next steps</DocsH2>
        <CardGrid>
          <LinkCard
            title="Labels and VM sizes"
            text="Give each job the VM size that it needs."
            to={paths.labelsReference}
          />
          <LinkCard
            title="Move your workflows"
            text="The repositories that use ciproxy, and the software of a job."
          />
          <LinkCard
            title="How ciproxy works"
            text="Warm runners, slots, overflow, and the cache."
            to={paths.howCiproxyWorks}
          />
        </CardGrid>
      </div>
    </DocsShell>
  );
}
