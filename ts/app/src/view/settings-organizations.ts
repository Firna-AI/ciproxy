// The Organizations tab: each organization of the workspace with the day it
// joined, its state, its repository access with the counts of the latest
// complete repository snapshot, and the actions that its state allows. A
// linked organization belongs to the workspace, also while it is inactive or
// its App is suspended. A removed one left when an owner removed the App on
// GitHub; the tab keeps it until its data goes, with the deadline of a new
// install that keeps its job history. A day or a count that the API does not
// know stays out.

import type { ApiFailure } from "../api/client.ts";
import type { OrganizationView } from "../api/schema.ts";
import type { SettingsView } from "../api/settings-schema.ts";
import { plansHref } from "./billing-routes.ts";
import type { FailureCopy } from "./claim.ts";
import { formatDeadline, formatPlainDay } from "./format.ts";

export type StatusTone = "warn" | "idle";

export type OrganizationStatus = {
  text: string;
  tone: StatusTone;
  /** The lines under the status, such as the reason of each hold. */
  lines: readonly string[];
};

export type OrganizationRow = {
  id: string;
  login: string;
  /** "Since 1 September": the day it joined, for a linked organization. */
  since: string | null;
  state: "linked" | "removed";
  status: OrganizationStatus | null;
  access: string;
  /** Plans, where a person who pays chooses Team. */
  chooseTeam: string | null;
  turnOn: boolean;
  repositories: boolean;
  takeOut: boolean;
  installAgain: boolean;
};

/**
 * The facts that word a hold: a row of the Settings read, or an organization
 * of the inactive banner of the API, which has no profile of the person.
 */
export type HoldFacts = Pick<OrganizationView, "added_by" | "activation">;

/**
 * The person who added an organization: the name that ciproxy kept, else the
 * login, else the GitHub ID; null when the API names nobody.
 */
export function adderName(organization: HoldFacts): string | null {
  const person = organization.added_by ?? null;
  if (person !== null) {
    return person.name ?? person.login ?? `GitHub user ${person.id}`;
  }
  const id = organization.activation.added_by ?? null;
  return id === null ? null : `GitHub user ${id}`;
}

/**
 * The reason of a hold, in the words of a row or a banner. `subject` names
 * the organization, and `lead` says whether the reason starts a sentence.
 */
export function holdReason(
  organization: HoldFacts,
  reason: HoldFacts["activation"]["reasons"][number],
  subject = "it",
  lead = true,
): string {
  if (reason === "billing_upgrade") return "Free includes 1 organization";
  const adder = adderName(organization);
  if (adder !== null)
    return `${adder}, who added ${subject}, is no longer an Admin`;
  return `${lead ? "The" : "the"} person who added ${subject} is no longer an Admin`;
}

/**
 * The organizations that the rule of the last organization counts: each
 * linked one, also an inactive or a suspended one. A removed one left the
 * workspace, so it does not count.
 */
export function linkedCount(
  organizations: readonly OrganizationView[],
): number {
  return organizations.filter((item) => item.state !== "removed").length;
}

export type FreeGuidance = {
  /** The notice that Free runs one organization, with Compare plans. */
  notice: boolean;
  /** The sentence that a new organization stays inactive until Team. */
  caption: boolean;
};

/**
 * The guidance of the tab about an organization added on Free. The API says
 * whether a new organization would need Team. Then the caption says that it
 * stays inactive until Team, and while one organization is linked, the
 * notice offers Team. Add stays an action of every Admin.
 */
export function freeGuidance(
  settings: Pick<
    SettingsView,
    "new_organization_requires_upgrade" | "organizations"
  >,
): FreeGuidance {
  const upgrade = settings.new_organization_requires_upgrade;
  return {
    notice: upgrade && linkedCount(settings.organizations) === 1,
    caption: upgrade,
  };
}

function repositoriesWord(count: string): string {
  return count === "1" ? "repository" : "repositories";
}

/**
 * The repository access of an organization, with the counts of its latest
 * complete repository snapshot: "All 14 private repositories" or "3 of 5
 * private repositories". While the public switch is on, the counts include
 * the public repositories: "All 16 repositories". Without a snapshot it
 * names the policy only.
 */
export function accessText(organization: OrganizationView): string {
  if (organization.state === "removed") return "No repository access";
  const all = organization.access.mode === "all_private";
  const withPublic = organization.public_repositories.allowed;
  const kind = withPublic ? "" : "private ";
  const counts = organization.repositories ?? null;
  if (counts === null) {
    return all ? `All ${kind}repositories` : `Selected ${kind}repositories`;
  }
  const total = withPublic
    ? String(BigInt(counts.private) + BigInt(counts.public))
    : counts.private;
  const allowed = withPublic
    ? String(BigInt(counts.allowed_private) + BigInt(counts.allowed_public))
    : counts.allowed_private;
  if (BigInt(total) === 0n) return `No ${kind}repositories`;
  const word = repositoriesWord(total);
  return all
    ? `All ${total} ${kind}${word}`
    : `${allowed} of ${total} ${kind}${word}`;
}

function status(
  organization: OrganizationView,
  timeZone?: string,
): OrganizationStatus | null {
  if (organization.state === "removed") {
    const deadline = organization.delete_after ?? null;
    return {
      text: "App removed",
      tone: "idle",
      lines:
        deadline === null
          ? []
          : [
              `Install it again before ${formatDeadline(deadline, timeZone)} to keep its job history`,
            ],
    };
  }
  const { activation } = organization;
  if (activation.reasons.length > 0) {
    return {
      text: "Inactive",
      tone: "warn",
      lines: activation.reasons.map((reason) =>
        holdReason(organization, reason),
      ),
    };
  }
  if (organization.state === "suspended") {
    return { text: "App suspended", tone: "warn", lines: [] };
  }
  if (activation.preparing) {
    return {
      text: "Preparing",
      tone: "idle",
      lines: ["Its jobs start once ciproxy finishes the setup on GitHub"],
    };
  }
  return null;
}

export function organizationRows(
  organizations: readonly OrganizationView[],
  timeZone?: string,
): OrganizationRow[] {
  const severalLinked = linkedCount(organizations) > 1;
  return organizations.map((organization) => {
    const removed = organization.state === "removed";
    const { activation } = organization;
    const upgrade = activation.upgrade ?? null;
    const joined = organization.joined_at ?? null;
    return {
      id: organization.id,
      login: organization.login,
      since:
        removed || joined === null
          ? null
          : `Since ${formatPlainDay(joined, timeZone)}`,
      state: removed ? "removed" : "linked",
      status: status(organization, timeZone),
      access: accessText(organization),
      chooseTeam:
        !removed && upgrade !== null ? plansHref(upgrade.workspace_id) : null,
      turnOn: !removed && activation.can_enable,
      repositories: !removed,
      takeOut: !removed && severalLinked,
      installAgain: removed,
    };
  });
}

/**
 * Who added an organization that waits for an Admin, and on which day:
 * "Ana Souza added mokly-studio on 8 December and is no longer an Admin."
 */
export function addedByText(
  organization: OrganizationView,
  timeZone?: string,
): string {
  const { login } = organization;
  const adder = adderName(organization);
  if (adder === null) {
    return `The person who added ${login} is no longer an Admin.`;
  }
  const joined = organization.joined_at ?? null;
  const day = joined === null ? "" : ` on ${formatPlainDay(joined, timeZone)}`;
  return `${adder} added ${login}${day} and is no longer an Admin.`;
}

export type OrganizationAction =
  "rename" | "take-out" | "turn-on" | "repositories";

const failureTitles: Readonly<Record<OrganizationAction, string>> = {
  rename: "Unable to rename the workspace",
  "take-out": "Unable to take the organization out",
  "turn-on": "Unable to turn on the organization",
  repositories: "Unable to save the repository access",
};

export function organizationFailure(
  failure: ApiFailure,
  action: OrganizationAction,
): FailureCopy {
  const conflict =
    failure.kind === "problem" && failure.problem.code === "conflict";
  return {
    title: failureTitles[action],
    body:
      failure.kind === "network"
        ? "Check the connection, then try again."
        : action === "take-out" && conflict
          ? "The last organization of a workspace stays in it."
          : "ciproxy could not finish the change. Try again.",
  };
}
