# Job routing

This doc states the slots of an own machine, where each job runs, and the
warm runners. It also states what happens when a part fails.
[Labels](labels.md) states which jobs use ciproxy and the size of each job.

## Terms

- **slot:** 2 vCPU and 8 GB of an [own machine](agent.md#terms).
- **host reserve:** the threads, memory, and disk that the
  [agent](agent.md#terms) keeps for the host of an own machine.
- **image budget:** the separate disk space for images and their downloads.
- **job disk:** the disk that the image budget and host reserve leave for
  the [job VMs](agent.md#job-vms) and the [machine cache](cache.md#terms).
- **runner:** the GitHub Actions runner program that takes one job, in a
  [job VM](agent.md#job-vms) or in a [sandbox](overflow.md#terms) on
  [Boat](overflow.md#terms).
- **warm runner:** a runner on an own machine that is registered with
  GitHub before a job arrives.
- **overflow wait:** how long a job waits for an own machine before
  ciproxy starts a runner for it on Boat.

## Slots

- A job takes the smallest number of slots that covers both the vCPU and
  the memory of its [size](labels.md#terms).
- That number is the larger of the vCPU divided by 2 and the memory
  divided by 8 GB, each rounded up.
- Each slot is free, holds a warm runner, or holds a job.
- The host reserve keeps a quarter of the hardware threads and memory.
- [Disk](job-routing-capacity.md#disk) gives the separate image budget and
  disk reserve.
- The rest of the threads and the memory forms whole slots.
- One vCPU is one hardware thread.
- The slots of an own machine are the smaller of these two numbers:
  - three quarters of its hardware threads, divided by 2 and rounded down
  - three quarters of its memory, divided by 8 GB and rounded down
- The agent reports the slots and the disk of a machine when it connects.

### Slots on a Mac

- The same slot rule holds on a [Mac](agent.md#terms).
- A Mac also runs at most 2 job VMs at a time, warm runners included, as
  [Platforms](agent.md#platforms) says.
- So the job VMs of a Mac are the smaller of 2 and the number that its
  slots and its job disk hold.
- Example: a Mac mini with 10 threads and 16 GB keeps 2.5 threads and 4 GB
  for the host. Its memory gives 1 slot, so it runs 1 job of `ciproxy-macos`.
- Example: a Mac with 16 threads and 64 GB has 6 slots. It runs 2 jobs of
  `ciproxy-macos` at a time, and 4 of its slots stay free.
- **Decision:** a Mac uses the slot rule of Linux and a limit of 2 job VMs.
  Rejected: at most 2 slots on a Mac, because a label of 2 slots would then
  leave a large Mac with one job. Rejected: a slot rule only for Macs,
  because the scaler and the label dialog would then need a second rule.
  This is a proposal until the user decides it.

### Disk

[Disk](job-routing-capacity.md#disk) gives the image budget, the job disk,
and the complete root of each job VM. It also gives the spare disk, and how
the machine cache and the Docker disks share the job disk.

### Fit

[Fit](job-routing-capacity.md#fit) says when a size fits an own machine,
and how many jobs of one size the machine runs at a time.

### Worked examples

[Worked examples](job-routing-examples.md) covers slots, the 250 GB minimum,
and a mini PC whose disk limits concurrent jobs.

## Where a job runs

### Own machines first

- GitHub gives each waiting job to any idle runner of its label.
- ciproxy decides how many runners start and where, not which job a
  runner takes.
- So the dashboard shows no machine for a waiting job.
- A job waits up to the overflow wait for enough free slots and available
  job disk for its complete root on one own machine.
- ciproxy starts one Boat runner for each job that has waited the overflow
  wait.
- The overflow wait applies only to a job that an own machine can run.
- An own machine can run a job when the label allows own machines, the
  machine has the [platform](labels.md#platform) of the label, and the size
  of the job fits the machine.
- **Decision:** a job runs only on a machine of the platform of its label.
  Reason: a macOS job needs macOS and Xcode, and a Linux job needs Linux.
- The machine must also be connected, must have reported its selected
  [image](agent.md#the-image), and must not be
  [draining](agent.md#drain-and-remove).
- ciproxy starts no runner on a machine before it reports its selected
  image.
- Until then, the dashboard shows a connected machine as preparing, as
  [Install](agent.md#install) says.
- **Decision:** the dashboard shows the machine state that routing uses.
  Rejected: a copy of the routing rule in the dashboard, because a copy can
  drift from routing.
- When no own machine can run a job, ciproxy starts a Boat runner for it
  at once, if Boat can take the job.
- A job of a macOS label never gets a Boat runner, and no overflow wait
  applies to it.
- It waits in GitHub until a Mac that can run it has a free place, as
  [Platform](labels.md#platform) says.
- ciproxy never re-runs a job by itself, for example after an own machine
  goes offline.

### The overflow wait

- The customer sets the overflow wait of the workspace in Settings under
  Overflow, with "Start on Boat after a job waits".
- The overflow wait is 0, 15, 30, 60, or 120 seconds, and 30 seconds by
  default.
- The dashboard shows these values as "At once", "15 seconds",
  "30 seconds", "1 minute", and "2 minutes".

### When Boat cannot take a job

- The customer turns [overflow](overflow.md#terms) on or off for the
  workspace with "Use Boat when your machines are busy".
- This switch is in Settings under Overflow.
- ciproxy starts a Boat runner for a job only when overflow is on, the
  label of the job allows Boat, and Boat is available.
- A macOS label never allows Boat.
- Boat is unavailable before the customer connects Boat and after Boat
  rejects the key, as [The Boat account](overflow.md#the-boat-account)
  says.
- Boat is also unavailable at the [spend limit](overflow.md#spend-limit).
- While Boat cannot take a job, the job runs on own machines only and
  waits there for free slots and available job disk.
- A job that neither an own machine nor Boat can take stays queued in
  GitHub until one of them can.

### Public placement

- The jobs of public repositories come through the scale sets of the
  public runner group, as [Runner groups](security.md#runner-groups) says.
- Each label has a scale set in each runner group of an organization.
- With the [public placement](security.md#terms) "Your machines and Boat",
  the jobs of public repositories follow the same rules as private jobs.
- With "Boat only", ciproxy starts no runner on an own machine for a job of
  a public repository.
- With "Boat only", ciproxy starts a Boat runner for such a job at once,
  when Boat can take the job. The overflow wait does not apply.
- With "Boat only", a job of a label that does not allow Boat gets no
  runner, and GitHub keeps it queued.
- A macOS label never allows Boat. So a macOS job of a public repository
  needs "Your machines and Boat".
- The label dialog and the live queue say so.

### Refused jobs

- A job that the [fork rule](security.md#the-fork-rule) refuses ends
  before its first step, on an own machine and on Boat.
- GitHub cannot give a job to another runner after a runner takes it. So a
  refused job fails, and does not move to a GitHub-hosted runner.
- The job log says that ciproxy refused the job because its code comes
  from a fork.
- The job log gives a `runs-on` line that sends fork jobs to a
  GitHub-hosted runner:

```yaml
runs-on: ${{ github.event.pull_request.head.repo.fork && 'ubuntu-latest' || 'ciproxy' }}
```

- The job VM or the sandbox of a refused job ends with the job.
- The dashboard shows a refused job as "Refused: fork".
- ciproxy never re-runs a refused job.
- A refused job is not a [start](metering.md#starts).
- **Decision:** a refused job fails at once, before its first step.
  Rejected: no runner for a fork job, so that it waits until GitHub cancels
  it, because a warm runner can still take the job.

### What the dashboard shows

- The live queue shows the running jobs, the waiting jobs, the own slots
  in use, and the jobs on Boat.
- For each job, the dashboard shows where it ran: the own machine and its
  slot, or Boat.
- It also shows how long the job waited for a runner, and why it ran
  there.
- An example of a reason is "A warm runner was ready, so the job started
  at once."
- Another example is "Your machines were full, so the job started on Boat
  after 30 seconds."
- The waited time runs from the moment GitHub queued the job to the moment
  a runner took it.
- The job page also shows the label of the job and the VM size that ran it.

## Warm runners

- **Decision:** own machines keep warm runners. Reason: jobs start at
  once.
- Each own machine has a warm runner count, which is 2 by default.
- The customer sets the count of each machine on its machine page.
- On a Linux machine, warm runners serve the label `ciproxy` only.
- On a Mac, warm runners serve the label `ciproxy-macos` only.
- When the workspace has no label `ciproxy-macos`, its Macs keep no warm
  runners.
- On a Mac, the warm runners also count against the limit of 2 job VMs.
- Warm runners serve the private runner group only, as
  [Runner groups](security.md#runner-groups) says.
- So a job of a public repository always gets a new runner.
- **Decision:** warm runners serve the private runner group only.
  Rejected: warm runners in the public runner group, because a warm runner
  then waits on an own machine for the jobs of every public repository.
  Reason: the warm runner count of a machine stays one count.
- Each warm runner belongs to one organization of the workspace.
- GitHub gives a waiting job of the label of a warm runner to a ready warm
  runner of its organization at once.
- In a workspace with several organizations, the warm runner count of a
  machine stays one count.
- ciproxy gives each warm runner to an organization by the recent jobs of
  the label of the warm runner in each organization.
- The recent jobs are the jobs of the last 24 hours, with equal weight.
- The recent jobs are the jobs of the private runner group only.
- Each organization gets a share of the count in proportion to its recent
  jobs, rounded down. Each runner left over goes to the organization with
  the most recent jobs that has the fewest warm runners.
- When no organization has a recent job, the warm runners go to the
  organizations in turn.
- **Decision:** one warm runner count for each machine, shared by the
  organizations of the workspace by their recent jobs. Rejected: a count
  for each organization, because more VMs then stay idle. Rejected: a count
  for each organization on each machine page, because it adds a control.
  Reason: the warm runners go where the jobs arrive.
- A job of another label gets a new runner in a fresh job VM, in free
  slots and available job disk.
- A default warm runner holds 1 slot and the root for 20 GB of free job
  disk, including its image and filesystem allowance.
- A warm runner never keeps a waiting job from an own machine.
- ciproxy stops warm runners to free the slots, the job disk, and on a Mac
  the place of a job VM, that a waiting job needs.
- ciproxy starts warm runners up to the count of a machine, only in free
  slots and available job disk that no waiting job needs.
- When a warm runner takes a job, ciproxy starts a new warm runner in a
  fresh job VM when its slots and its disk are free.
- A draining machine keeps no warm runners.

## Failures

### Control plane outage

- No new runner starts on an own machine or on Boat until the control
  plane is back.
- Jobs without a runner stay queued in GitHub, and they start when the
  control plane is back.
- A control plane outage never stops a running job.

### Own machine offline

- [Connection](agent.md#connection) says when an own machine is offline.
- The dashboard shows no slots for an offline machine.
- ciproxy starts no runner on an offline machine.
- New jobs run on the other own machines and on Boat.
- Ready warm runners of an offline machine that still reach GitHub keep
  taking jobs.
- ciproxy does not stop or re-run the running jobs of an offline machine.
- GitHub decides the result of those jobs.
- When the machine is back, the dashboard shows its slots again.

### Boat fails

- While Boat refuses or fails to start sandboxes, new jobs run on own
  machines only and wait there for free slots and available job disk.
- ciproxy keeps trying Boat for the waiting jobs, as
  [Refused sandboxes](overflow.md#refused-sandboxes) says.
- A job that no own machine can run waits until Boat starts a sandbox for
  it.

### Queue time limit of GitHub

- A queued job stays in GitHub until a runner takes it or the queue time
  limit of GitHub ends it.
- ciproxy does not change that limit.

## Related docs

- [Architecture](../architecture.md): the components and the data flow.
- [Job routing capacity](job-routing-capacity.md): the disk of an own
  machine and the fit of a job.
- [Labels](labels.md): which jobs use ciproxy, the labels, and their sizes.
- [Agent](agent.md): own machines, job VMs, the connection, and drain.
- [Overflow](overflow.md): Boat, the spend limit, and refused starts.
- [Cache](cache.md): the machine cache, which uses the available job disk.
- [Security](security.md): repository access.
- [Workspaces](workspaces.md): the organizations whose jobs the labels of a
  workspace serve.
