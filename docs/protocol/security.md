# Security

This doc states the security requirements of ciproxy: sign-in, access,
GitHub permissions, keys, isolation, and job data.
[Workspaces](workspaces.md) states which organizations a workspace holds.

## Terms

- **runner right:** the GitHub right to manage the self-hosted runners of
  an [organization](workspaces.md#terms). Every owner of the organization
  has it.
- **public repository:** a GitHub repository that every GitHub user can
  read and fork.
- **head repository:** the repository that the code of a workflow run comes
  from, as the workflow-run API of GitHub gives it.
- **fork job:** a job of a public repository whose run has a head
  repository other than the repository of the run.
- **trusted job:** a job of a public repository that is not a fork job.
- **public placement:** where the trusted jobs of the public repositories
  of an organization run: "Your machines and Boat" or "Boat only".

## Sign-in and access

- A person signs in to the [dashboard](../architecture.md#components) with
  GitHub.
- ciproxy has no password of its own.
- When a sign-in does not finish, the dashboard shows an error and the same
  sign-in button.
- A sign-in lasts 30 days.
- After that, every page of the dashboard opens sign-in with a notice that
  says why, and the same button signs in again.
- While a sign-in lasts, ciproxy checks the organization memberships of the
  person with GitHub each hour.
- **Decision:** a sign-in lasts 30 days, with a membership check each hour.
  Rejected: a check only at sign-in, because a person could then keep
  access for 30 days after leaving. Reason: access ends soon after a person
  leaves the organization.
- [Add an organization](workspaces.md#add-an-organization) says how a
  person installs the ciproxy GitHub App on an organization, and which
  [workspace](workspaces.md#terms) the organization joins.

### Roles

- ciproxy controls access to a workspace with its own roles: Admin,
  Billing, and Viewer.
- **Decision:** ciproxy controls access with its own roles. Rejected:
  access by the runner right only, because a person who only pays or only
  views the jobs would then need the runner right. Rejected: mirroring the
  repository access of GitHub, because many pages would then need states
  that are filtered for each person.
- A Viewer sees the jobs, the machines, the savings report, and Plan and
  usage, and changes nothing.
- A person with the Billing role sees all that a Viewer sees.
- A person with the Billing role also manages the plan, the add-ons, and
  the invoices, as [Checkout](billing.md#checkout) says.
- An Admin can do everything: manage the machines, the labels, the
  settings, the organizations, the Boat account, the roles, and the
  billing.
- Only an Admin sees Settings, because Settings changes only what an Admin
  may change.
- **Decision:** each role contains the one below it, so Billing contains
  Viewer, and Admin contains Billing. Rejected: a Billing role that sees
  only the billing pages.
- A person who can see the jobs sees the jobs of all repositories of every
  organization of the workspace, also of those that the person cannot read
  on GitHub.
- An Admin adds own machines and connects the Boat account. ciproxy checks
  no GitHub right for it.
- An own machine and the Boat account run the jobs of every organization of
  the workspace, with their secrets.
- So the Admin role is the trust to control the runners of every
  organization of the workspace.
- When an Admin gives a person the Admin role, the dialog says that an
  Admin can add machines and connect Boat, which run the jobs and their
  secrets of every organization of the workspace.
- An organization that wants other people to control its runners uses a
  workspace of its own.
- **Decision:** adding a machine needs the Admin role only, in a workspace
  with any number of organizations. Rejected: the Admin role together with
  the runner right, because with several organizations the rule became too
  complex to understand and manage. Rejected: the runner right of every
  organization, a confirmation by each new organization, and a consent for
  each pair of machine and organization. Reason: the grant of the role is
  the one explicit step of trust, and its dialog names it.

### Who gets a role

- The person who installs the ciproxy GitHub App on the first organization
  of a new workspace becomes the first Admin of the workspace. When an
  owner approves an install that a member asked for, the member who asked
  becomes the first Admin.
- A role needs current membership of an organization of the workspace.
- A person who is no longer a member of any organization of the workspace
  loses the role and the access at the next membership check.
- **Decision:** a role needs current membership of an organization of the
  workspace. Rejected: roles for people outside its organizations. Reason:
  GitHub stays the source of who belongs to the customer.
- A member of an organization of the workspace with no role asks for access
  by signing in.
- Such a member sees only a page that asks an Admin for access.
- An Admin sees each request for access, and can give the person a role.
- **Decision:** a member asks for access by signing in, and an Admin grants
  a role. Rejected: a list of all members of the GitHub organization.
  Reason: the person's own sign-in proves membership without a full member
  list.
- The Members tab of Settings shows the number of open requests for
  access.
- The page that asks for access names the Admins of the workspace, so that
  the person can ask them.
- **Decision:** a count on the Members tab tells the Admins of a request,
  and the page that asks for access names the Admins. Reason: ciproxy
  sends no email.
- An owner of an organization of the workspace can claim the Admin role
  when the workspace has no Admin, or when the person owns every
  organization of the workspace.
- An owner with the Billing or the Viewer role claims the Admin role from
  the account menu.
- Membership and owner checks use the person's own GitHub App sign-in.
- The App has "Members", read, configured for these checks of the person's
  own organization memberships.
- **Decision:** an owner claims the Admin role when the workspace has no
  Admin, or when the person owns every organization of it. Rejected: a
  claim by every owner of any organization, because an owner of a later
  organization could then take over the workspace of another. Reason: no
  workspace loses control of its runners, and no organization takes over
  another.

## GitHub App permissions

- The ciproxy GitHub App asks for "Self-hosted runners", read and write, to
  start a runner for each job.
- The app asks for "Metadata", read, to list the repositories.
- The app asks for "Members", read, to check the person's own organization
  memberships and ownership with that person's App user token.
- **Decision:** the App asks for "Members", read. Rejected: a separate
  OAuth sign-in with `read:org`, and roles based only on visible
  installations. Reason: one sign-in proves current membership and
  ownership, which the workspace roles require.
- The app asks for "Actions", read, to read the event and the head
  repository of the run of each job from the GitHub API.
- ciproxy needs these facts for
  [trusted write-back](cache.md#trusted-write-back), for the
  [Docker disks](cache.md#docker-disks), and for the
  [fork rule](#the-fork-rule).
- The "Actions" permission also lets the app read the logs and the
  artifacts of each run. The control plane never reads them.
- The app asks for no other permission.
- The machine checks the job's runtime-token signature, issuer, validity,
  and assignment identity outside the job VM.
- Its signed write scope supplies the full ref, as
  [Trusted write-back](cache.md#trusted-write-back) says.
- A failed check selects the unknown-ref rules of
  [Cache scopes](cache.md#cache-scopes), without failing the job.
- **Decision:** the App uses these four permissions. The API supplies the
  event and head repository, and the checked token supplies the full ref.
  Rejected: the API alone, because its branch name can also name a tag.
  Rejected: a hook or an organization webhook, because the checked token
  needs no setup-order trust or manual webhook. Rejected: no checked ref,
  because it prevents trusted shared writes and persistent Docker changes.

## Repository access

- ciproxy runs the jobs of the private repositories that the customer
  allows.
- An organization can also allow its public repositories. ciproxy then
  runs their trusted jobs and refuses their fork jobs, as
  [The fork rule](#the-fork-rule) says.
- Each organization of a workspace keeps its own repository access.
- In Settings under Organizations, the customer allows all private
  repositories or selected repositories of each organization.
- The choice of all private repositories includes the new private
  repositories that ciproxy can see.
- A job of a repository that is not allowed gets no ciproxy runner, and
  GitHub keeps it queued.
- GitHub decides which repositories ciproxy can see.
- The customer changes these repositories on GitHub.

### Public repositories

- Each organization has the switch "Also allow public repositories". It is
  off by default.
- While the switch is off, a job of a public repository never reaches a
  ciproxy runner, and the repository keeps its current runners.
- The switch shows this risk text: "Anyone on GitHub can open a pull
  request on a public repository. ciproxy refuses the jobs of pull requests
  from forks, so their code never runs on your runners."
- While the switch is on, the public repositories follow the choice of the
  organization. All repositories includes every public repository that
  ciproxy can see, also a new one. Selected repositories lists the public
  repositories beside the private ones.
- Each organization also chooses its public placement. "Boat only" is the
  default.
- With "Boat only", no job of a public repository runs on an own machine.
- A public macOS job needs "Your machines and Boat", because Boat has no
  macOS sandboxes.
- [Public placement](job-routing.md#public-placement) gives the routing.
- **Decision:** an organization allows its public repositories with a
  separate switch, off by default, beside the risk text. Rejected: public
  repositories in the same list as private ones with no switch, because
  the risk then needs no explicit choice.
- **Decision:** each organization chooses the public placement, with "Boat
  only" as the default. Rejected: the same runners for every repository,
  because an own machine is then open to every public repository by
  default. Rejected: Boat only for every organization, because public
  macOS jobs then cannot run.
- **Decision:** the public repositories follow the choice of all or
  selected repositories. Rejected: a switch that always allows every public
  repository, because a customer could then not allow one public
  repository alone. Reason: one choice for each organization.

### Runner groups

- Each organization has a private runner group and a public runner group
  on GitHub.
- The private runner group holds the allowed private repositories, and
  does not allow public repositories.
- The public runner group holds only the allowed public repositories, and
  allows public repositories.
- ciproxy keeps scale sets in the public runner group only while the switch
  is on. When the switch turns off, the group stays on GitHub with no scale
  set, so no runner takes a job through it.
- When a repository turns public, GitHub stops giving its jobs to the
  runners of the private runner group, because that group does not allow
  public repositories.
- ciproxy reads the visibility of each repository at the
  [repository refresh](../../crates/ciproxy-github/scale-sets.md#repository-access),
  and moves the repository to the group of its visibility.
- **Decision:** two runner groups for each organization. Rejected: one
  runner group that allows public repositories, because one wrong refresh
  then opens every runner to every public repository. Reason: GitHub
  itself keeps public repositories out of the private runner group.

### The fork rule

- ciproxy refuses each fork job, with every event, also
  `pull_request_target`.
- ciproxy also refuses a job of the public runner group when GitHub gives
  no head repository for its run.
- ciproxy also refuses a job of the public runner group when it cannot read
  the run facts of the job.
- ciproxy reads the head repository from the workflow-run API of GitHub,
  never from the job VM or the sandbox.
- ciproxy applies the fork rule to every job of the public runner group.
- ciproxy refuses the job before its first step, as
  [Refused jobs](job-routing.md#refused-jobs) says.
- The fork rule does not apply to the jobs of private repositories.
  GitHub runs no workflow from a fork of a private repository unless the
  organization allows it, and only a person who can read the repository can
  fork it.
- ciproxy cannot see which code a trusted job checks out.
- A trusted workflow that checks out the code of a fork, for example after
  an `issue_comment` event, runs that code on a ciproxy runner. The
  customer is responsible for such a workflow, as on GitHub-hosted runners.
- **Decision:** ciproxy runs trusted jobs only, and refuses fork jobs.
  Rejected: fork jobs on Boat only, because their code then runs on the Boat
  bill of the customer with internet access. Rejected: fork jobs on every
  runner with a warning, because the code of a stranger then runs on the
  machines of the customer. Rejected: private repositories only, because
  public macOS jobs can wait a long time for a GitHub-hosted runner.
- **Decision:** the fork rule covers every event. Rejected: a rule for
  `pull_request` only, because a `pull_request_target` workflow has the
  secrets and often checks out the code of the fork.
- **Decision:** missing facts refuse the job. Reason: the code of an unknown
  source is not trusted.
- **Decision:** the fork rule applies to every job of the public runner
  group. Rejected: a rule for each repository by its saved visibility,
  because a repository can turn public between two refreshes.

## Key custody

- The GitHub App private key stays in the
  [control plane](../architecture.md#components).
- The Stripe keys stay in the control plane.
- ciproxy stores the [Boat](overflow.md#the-boat-account) key of a
  workspace encrypted.
- ciproxy uses the Boat key only for the
  [sandboxes](overflow.md#overflow-runners) of that workspace.
- The dashboard never shows the Boat key after the customer saves it.
- ciproxy never sends the Boat key to an own machine, a
  [job VM](agent.md#job-vms), or a sandbox.
- A sandbox holds only a token that reports the end of its own runner, as
  [Overflow runners](overflow.md#overflow-runners) says. Job code can read
  this token, but it can only end its own job.
- [Install](agent.md#install) says which workspace an install token belongs
  to and how long it works.
- The [machine credential](agent.md#machine-identity) stays on its machine,
  where only root can read it.
- The machine credential stops working when a person removes the machine,
  as [Drain and remove](agent.md#drain-and-remove) says.
- A runner registration works for one runner only.
- Stripe takes the card in [Checkout](billing.md#checkout) and in the
  [customer portal](billing.md#customer-portal), so the card never reaches
  ciproxy.

## Tenant isolation

- Each workspace has its own machines, [labels](labels.md),
  settings, keys, caches, and data.
- An own machine runs the jobs of every organization of its workspace, each
  in a fresh [job VM](agent.md#job-vms).
- An own machine never runs a job of another workspace.
- The repositories of all the organizations of a workspace keep their cache
  entries and their Docker disks apart, as [Job isolation](#job-isolation)
  says.
- **Decision:** an own machine runs the jobs of every organization of its
  workspace, and tenant isolation holds between workspaces. Rejected: own
  machines for each organization. Reason: one fleet serves the customer,
  and the cache scopes already keep the repositories apart.

## Job isolation

- Each job on an own machine runs in a fresh
  [job VM](agent.md#job-vms).
- So a job never reads the files or the secrets of another job.
- On Boat, each job runs in its own sandbox, as
  [Overflow runners](overflow.md#overflow-runners) says.
- A job VM cannot reach another job VM, the agent, or the host of its own
  machine.
- A job VM can reach the [machine cache](cache.md#cache-tiers) of its own
  machine.
- Apart from the machine cache, a job VM reaches the internet only.
- A job VM cannot reach a private network or a cloud metadata service, also
  when its machine can reach them.
- **Decision:** a job VM reaches the internet only, as on GitHub-hosted
  runners, so a job behaves the same on an own machine and on Boat.
  Rejected: the private networks too, as on a classic self-hosted runner,
  because the code of a pull request could then probe the internal network
  and read the cloud credentials of the host.
- Cache entries and Docker disks follow the isolation rules of
  [Cache scopes](cache.md#cache-scopes),
  [Trusted write-back](cache.md#trusted-write-back), and
  [Docker disks](cache.md#docker-disks).

## Secrets and job data

- Code and secrets go from GitHub straight to the runner.
- The control plane never receives, stores, or logs the code, the secrets,
  the logs, or the cache contents of a job.
- The control plane stores the job metadata that the dashboard shows.
- The job metadata is the name, workflow, repository, ref, result, place,
  times, label, [VM size](labels.md#terms) that ran, cache source, and
  [cache counts](cache.md#terms) of a job.
- The control plane also stores what the agent reports about each machine,
  as [Health](agent.md#health) says.
- Job logs stay on GitHub, and the job page links to them.
- [Removing the App](app-removal.md#removing-the-app) says when ciproxy
  deletes the data of an organization that removes the App.

## Data retention

- ciproxy keeps the job metadata of each finished job for 90 days, on every
  [tier](billing.md#tiers).
- Each page shows only the jobs of the job history of the tier.
- ciproxy keeps the daily totals of the
  [savings report](metering.md#savings-report) for 90 days.
- ciproxy keeps the last report of each own machine, and the cache hits of
  its last 7 days.
- ciproxy keeps the record of a person only while the person has a role or
  an open request for access.
- After 90 days, ciproxy deletes the job metadata and the daily totals.
- **Decision:** 90 days of job metadata on every tier. Rejected: the window
  of the current tier, 13 months of daily totals, and a setting that makes
  the window shorter. Reason: a tier change then deletes nothing, and an
  upgrade shows the older jobs at once.

## Related docs

- [Architecture](../architecture.md): the components and their boundaries.
- [Workspaces](workspaces.md): the organizations of a workspace, and what
  the workspace owns.
- [Agent](agent.md): machine identity, job VMs, and removal.
- [Cache](cache.md): cache scopes, trusted write-back, and Docker disks.
- [Overflow](overflow.md): the Boat account and its sandboxes.
- [Labels](labels.md) and [Job routing](job-routing.md): labels and
  runners.
- [Billing](billing.md): tiers, Checkout, and the customer portal.
- [Removing or suspending the App](app-removal.md): what ciproxy revokes,
  keeps, and deletes when an organization removes the App.
