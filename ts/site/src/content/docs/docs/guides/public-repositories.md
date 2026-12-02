---
title: Public repositories
description: Run the trusted jobs of public repositories, and refuse fork jobs.
---

By default, ciproxy runs the jobs of private repositories only. Each
organization can also allow its public repositories. ciproxy then runs their
trusted jobs, and refuses each job whose code comes from a fork.

- A **fork job** is a job of a workflow run whose head repository is not the
  repository of the run. It usually comes from a pull request of a person
  outside the repository.
- A **trusted job** is a job of a public repository that is not a fork job,
  for example a `push` job, or a `pull_request` job from a branch of the
  repository itself.

## Why public repositories need care

Anyone on GitHub can fork a public repository and open a pull request. A
pull request from a fork can change its workflow files, also the `runs-on`
line. So it can ask for any label that the repository can use, and its code
would then run on your runners. GitHub advises self-hosted runners for
private repositories only for this reason.

ciproxy refuses every fork job, so the code of a fork never runs on your
machines or in your Boat account.

## Allow public repositories

Only an Admin changes the repository access.

1. In ciproxy, open **Settings**, then **Organizations**, then the
   organization.
2. Turn on **Also allow public repositories**. The switch is off by default.
   It shows this risk text: "Anyone on GitHub can open a pull request on a
   public repository. ciproxy refuses the jobs of pull requests from forks,
   so their code never runs on your runners."
3. Choose where public jobs run. [Public placement](#public-placement) gives
   the options.

While the switch is on, the public repositories follow the repository
access of the organization:

- **All repositories** includes every public repository that ciproxy can
  see, also a new one.
- **Selected repositories** lists the public repositories beside the private
  ones. You can allow one public repository alone.

While the switch is off, a job of a public repository never reaches a
ciproxy runner. Keep the runners of your public repositories as they are.

GitHub decides which repositories ciproxy can see. Change them on GitHub, in
the installation of the ciproxy GitHub App.

### Two runner groups on GitHub

ciproxy keeps two runner groups for each organization on GitHub. The private
group holds the allowed private repositories, and does not allow public
repositories. The public group holds only the allowed public repositories.
ciproxy keeps the public group only while the switch is on.

When a repository turns public, GitHub stops giving its jobs to the runners
of the private group. ciproxy then moves the repository to the public group
at its next repository refresh.

## Public placement

Each organization chooses where the trusted jobs of its public repositories
run, under **Where public jobs run**:

- **Boat only** is the default. No job of a public repository runs on one of
  your machines. ciproxy starts a Boat runner for the job at once, with no
  overflow wait. A job of a label that does not allow Boat gets no runner,
  and GitHub keeps it queued.
- **Your machines and Boat:** the jobs of public repositories use the same
  runners and the same rules as private jobs.

Boat has no macOS sandboxes. So a macOS job of a public repository needs
**Your machines and Boat**.

Warm runners serve private repositories only. A job of a public repository
always gets a new runner in a fresh VM.

## The fork rule

- ciproxy refuses each fork job of a public repository, with every event,
  also `pull_request_target`.
- ciproxy reads the head repository of the run from the GitHub API, never
  from the job VM or the sandbox. So the code of a job cannot change it.
- When GitHub gives no head repository for the run, or ciproxy cannot read
  the facts of the run, ciproxy refuses the job too. The code of an unknown
  source is not trusted.
- The rule applies to every job of the public runner group.
- The rule does not apply to private repositories. GitHub runs no workflow
  from a fork of a private repository unless the organization allows it,
  and only a person who can read the repository can fork it.

### What ciproxy cannot see

ciproxy cannot see which code a trusted job checks out. A trusted workflow
can check out the code of a fork, for example after an `issue_comment`
event. That code then runs on a ciproxy runner. You are responsible for
such a workflow, as on GitHub-hosted runners.

## A refused job

- A refused job ends before its first step, on your machines and on Boat.
- GitHub cannot give a job to another runner after a runner takes it. So a
  refused job fails on GitHub. It does not move to a GitHub-hosted runner.
- The job log says that ciproxy refused the job because its code comes from
  a fork.
- **Jobs** in ciproxy shows the job as "Refused: fork".
- ciproxy never runs a refused job again.
- A refused job is not a start. Its job page says "Counts as no start".
- The Boat sandbox of a refused job still costs Boat seconds, and the
  [spend limit](/docs/guides/set-a-spend-limit/) counts them.

## Send fork jobs to GitHub-hosted runners

To run the jobs of fork pull requests on a GitHub-hosted runner, and all
other jobs on ciproxy, use this `runs-on` line:

```yaml title=".github/workflows/ci.yml"
runs-on: ${{ github.event.pull_request.head.repo.fork && 'ubuntu-latest' || 'ciproxy' }}
```

The job log of a refused job gives the same line.

## Recommended GitHub settings

- **Approval for fork pull request workflows:** set it to **All external
  contributors**, in the Actions settings of the organization or the
  repository. By default, GitHub asks for approval only when the author has
  never had a change merged into the repository. One merged typo fix then
  removes the check.
- **`pull_request_target`:** a `pull_request_target` run gets the secrets of
  the repository, and often checks out the code of the fork. From
  2 December 2026, GitHub blocks `pull_request_target` in public
  repositories, unless an Actions event policy allows it. Allow it only for
  the workflows that need it. ciproxy refuses the fork jobs of such a
  workflow too.

## Savings and starts

- A trusted job of a public repository is a start, as a job of a private
  repository is.
- The savings report leaves out the jobs of public repositories: their
  starts, their minutes, their costs on each alternative, and their Boat
  cost. GitHub-hosted standard runners are free for public repositories, so
  a saving for them would mislead.
- The report says how many jobs of public repositories it leaves out. The
  cost of your machines and the price of your plan stay whole.
