// Repository access of one organization of the workspace, mokly-ai, which
// the Organizations tab opens: which repositories can use ciproxy runners.
// The GitHub App installation decides which repositories ciproxy can see.
// The switch "Also allow public repositories" is off by default, beside its
// risk text. While it is on, the public repositories follow the choice of
// all or selected repositories, and the public placement says where their
// trusted jobs run: Boat only, the default, or your machines and Boat.

import { Check, ExternalLink } from "lucide-react";
import type { Viewport } from "@mokly/mokly";
import { RadioCard, RadioCardGroup } from "@firna/ui/radio";
import { Switch } from "@firna/ui/switch";

import { Action, TextLink, noop } from "../../components/actions.tsx";
import { Panel } from "../../components/page.tsx";
import { paths } from "../../components/paths.ts";
import { Tag } from "../../components/status.tsx";
import { org } from "../../fixtures/org.ts";
import {
  publicRepositories,
  publicRiskText,
  type PublicPlacement,
} from "../../fixtures/public-repositories.ts";
import { repositories, type Repository } from "../../fixtures/settings.ts";
import { SettingsFrame } from "./settings-frame.tsx";

export const repositoriesStates = [
  "all",
  "selected",
  "public",
  "public-selected",
] as const;
export type RepositoriesState = (typeof repositoriesStates)[number];

type Access = {
  /** All repositories, or only the selected ones. */
  selected: boolean;
  /** Where public jobs run, or null while the switch is off. */
  placement: PublicPlacement | null;
};

const access: Readonly<Record<RepositoriesState, Access>> = {
  all: { selected: false, placement: null },
  selected: { selected: true, placement: null },
  public: { selected: false, placement: "boat" },
  "public-selected": { selected: true, placement: "machines" },
};

/** One row of the selected list, with a Public tag on a public repository. */
function RepositoryRow({
  repo,
  isPublic,
}: {
  repo: Repository;
  isPublic: boolean;
}) {
  return (
    <li className="repo-row">
      <span
        className={`check${repo.selected ? " is-checked" : ""}`}
        aria-hidden="true"
      >
        {repo.selected ? <Check size={12} strokeWidth={3} /> : null}
      </span>
      <span className="small">
        {org.login}/{repo.name}
      </span>
      {isPublic ? <Tag>Public</Tag> : null}
    </li>
  );
}

function AccessChoice({ state }: { state: RepositoriesState }) {
  const { selected, placement } = access[state];
  const publicOn = placement !== null;
  const shown = publicOn
    ? [...repositories, ...publicRepositories]
    : repositories;
  const picked = shown.filter((repo) => repo.selected).length;
  const allBody = publicOn
    ? `${org.repositories} private and ${org.publicRepositories} public repositories, and new ones as you add them`
    : `${org.repositories} repositories, and new ones as you add them`;
  return (
    <>
      <RadioCardGroup label="Repository access">
        <RadioCard
          title={publicOn ? "All repositories" : "All private repositories"}
          body={allBody}
          checked={!selected}
          onPress={noop}
        />
        <RadioCard
          title="Selected repositories"
          body={
            selected
              ? `${picked} of ${shown.length} repositories`
              : "Only the repositories you pick"
          }
          checked={selected}
          onPress={noop}
        />
      </RadioCardGroup>
      {selected ? (
        <ul className="repo-list">
          {shown.map((repo) => (
            <RepositoryRow
              key={repo.name}
              repo={repo}
              isPublic={publicRepositories.includes(repo)}
            />
          ))}
        </ul>
      ) : null}
    </>
  );
}

function PublicChoice({ placement }: { placement: PublicPlacement | null }) {
  return (
    <div className="stack">
      <div className="stack-tight">
        <div className="toggle-row">
          <span className="strong">Also allow public repositories</span>
          <Switch
            value={placement !== null}
            onValueChange={noop}
            accessibilityLabel="Also allow public repositories"
          />
        </div>
        <p className="caption">{publicRiskText}</p>
      </div>
      {placement === null ? (
        <p className="caption">
          The {org.publicRepositories} public repositories of {org.login} keep
          their current runners.
        </p>
      ) : (
        <RadioCardGroup label="Where public jobs run">
          <RadioCard
            title="Boat only"
            body="Public jobs never run on your machines."
            checked={placement === "boat"}
            onPress={noop}
          />
          <RadioCard
            title="Your machines and Boat"
            body="Public jobs use the same runners as private ones."
            checked={placement === "machines"}
            onPress={noop}
          />
        </RadioCardGroup>
      )}
    </div>
  );
}

export function RepositoriesScreen({
  viewport,
  state,
}: {
  viewport: Viewport;
  state: RepositoriesState;
}) {
  return (
    <SettingsFrame viewport={viewport} active={paths.organizations}>
      <p className="small">
        <TextLink to={paths.organizations}>Organizations</TextLink>
        <span className="muted"> / </span>
        <strong>{org.login}</strong>
      </p>
      <Panel title="Repositories that use ciproxy runners">
        <div className="stack settings-form">
          <AccessChoice state={state} />
          <PublicChoice placement={access[state].placement} />
          <div className="row">
            <Action tone="primary">Save</Action>
          </div>
        </div>
      </Panel>
      <Panel title="GitHub App">
        <div className="spread spread-stack">
          <p className="small">
            GitHub decides which repositories ciproxy can see. Change them on
            GitHub.
          </p>
          <Action icon={ExternalLink} size="sm">
            Manage on GitHub
          </Action>
        </div>
      </Panel>
    </SettingsFrame>
  );
}
