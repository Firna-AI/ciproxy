// The repository policy of one organization: all repositories, which
// includes the new ones that ciproxy can see, or the selected ones, and the
// switch "Also allow public repositories" with the public placement. GitHub
// decides which repositories ciproxy sees. While the switch is off, only a
// private repository can be picked, and the saved picks of public
// repositories stay as they are. While it is on, "All" includes every public
// repository, and the list shows the public repositories after the private
// ones.

import type {
  OrganizationView,
  PublicPlacement,
  RepositoryPolicy,
  RepositorySelection,
} from "../api/schema.ts";
import type { RepositoryView } from "../api/settings-schema.ts";

export type AccessMode = RepositorySelection["mode"];

export type AccessDraft = {
  mode: AccessMode;
  /** The picked repositories, private and public, by ID. */
  picked: ReadonlySet<string>;
  /** The switch "Also allow public repositories". */
  publicAllowed: boolean;
  /** Where the trusted jobs of public repositories run. */
  placement: PublicPlacement;
};

/**
 * The draft of the saved policy. A switch from all to selected starts with
 * every repository picked that the access allows now.
 */
export function accessDraft(
  organization: OrganizationView,
  repositories: readonly RepositoryView[],
): AccessDraft {
  const { access, public_repositories: choice } = organization;
  const picked =
    access.mode === "selected"
      ? new Set(access.ids)
      : new Set(
          repositories
            .filter((repo) => repo.private || choice.allowed)
            .map((repo) => repo.id),
        );
  return {
    mode: access.mode,
    picked,
    publicAllowed: choice.allowed,
    placement: choice.placement,
  };
}

export function toggled(draft: AccessDraft, id: string): AccessDraft {
  const picked = new Set(draft.picked);
  if (picked.has(id)) picked.delete(id);
  else picked.add(id);
  return { ...draft, picked };
}

/**
 * The repositories that the list of selected repositories shows: the
 * private ones, then the public ones while the switch is on.
 */
export function shownRepositories(
  draft: AccessDraft,
  repositories: readonly RepositoryView[],
): RepositoryView[] {
  const privates = repositories.filter((repo) => repo.private);
  if (!draft.publicAllowed) return privates;
  return [...privates, ...repositories.filter((repo) => !repo.private)];
}

function savedIds(organization: OrganizationView): ReadonlySet<string> {
  const { access } = organization;
  return new Set(access.mode === "selected" ? access.ids : []);
}

/**
 * The selection of a save, with the IDs in the order of the list. While the
 * switch is off, the public repositories keep their saved picks, because
 * the form does not show them.
 */
export function selectionOf(
  organization: OrganizationView,
  draft: AccessDraft,
  repositories: readonly RepositoryView[],
): RepositorySelection {
  if (draft.mode === "all_private") return { mode: "all_private" };
  const saved = savedIds(organization);
  return {
    mode: "selected",
    ids: repositories
      .filter((repo) =>
        repo.private || draft.publicAllowed
          ? draft.picked.has(repo.id)
          : saved.has(repo.id),
      )
      .map((repo) => repo.id),
  };
}

/**
 * The request body of a save. While the switch is off, the placement stays
 * as saved, because the form does not show it.
 */
export function policyOf(
  organization: OrganizationView,
  draft: AccessDraft,
  repositories: readonly RepositoryView[],
): RepositoryPolicy {
  return {
    access: selectionOf(organization, draft, repositories),
    public_repositories: {
      allowed: draft.publicAllowed,
      placement: draft.publicAllowed
        ? draft.placement
        : organization.public_repositories.placement,
    },
  };
}

function sameSelection(
  next: RepositorySelection,
  saved: RepositorySelection,
): boolean {
  if (next.mode !== saved.mode) return false;
  if (next.mode === "all_private" || saved.mode === "all_private") return true;
  const before = new Set(saved.ids);
  return (
    next.ids.length === before.size && next.ids.every((id) => before.has(id))
  );
}

/** Whether the draft differs from the saved policy. */
export function changed(
  organization: OrganizationView,
  draft: AccessDraft,
  repositories: readonly RepositoryView[],
): boolean {
  const next = policyOf(organization, draft, repositories);
  const saved = organization.public_repositories;
  return (
    !sameSelection(next.access, organization.access) ||
    next.public_repositories.allowed !== saved.allowed ||
    next.public_repositories.placement !== saved.placement
  );
}

export type AccessTexts = {
  allTitle: string;
  allBody: string;
  selectedBody: string;
  /**
   * The line about the public repositories while the switch is off, when
   * GitHub shows some.
   */
  publicNote: string | null;
};

function count(value: number, one: string, many: string): string {
  return `${value} ${value === 1 ? one : many}`;
}

export function accessTexts(
  login: string,
  draft: AccessDraft,
  repositories: readonly RepositoryView[],
): AccessTexts {
  const privates = repositories.filter((repo) => repo.private).length;
  const publics = repositories.length - privates;
  const shown = shownRepositories(draft, repositories);
  const picked = shown.filter((repo) => draft.picked.has(repo.id)).length;
  const on = draft.publicAllowed;
  return {
    allTitle: on ? "All repositories" : "All private repositories",
    allBody: on
      ? `${privates} private and ${count(publics, "public repository", "public repositories")}, and new ones as you add them`
      : `${count(privates, "repository", "repositories")}, and new ones as you add them`,
    selectedBody:
      draft.mode === "selected"
        ? `${picked} of ${count(shown.length, "repository", "repositories")}`
        : "Only the repositories you pick",
    publicNote:
      on || publics === 0
        ? null
        : publics === 1
          ? `The public repository of ${login} keeps its current runners.`
          : `The ${publics} public repositories of ${login} keep their current runners.`,
  };
}

/** The risk text beside the switch, as the security guide gives it. */
export const publicRiskText =
  "Anyone on GitHub can open a pull request on a public repository. ciproxy refuses the jobs of pull requests from forks, so their code never runs on your runners.";
