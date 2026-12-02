// SPDX-License-Identifier: Apache-2.0
// Run the actual patched JobRunner for a refused job with local fake services.
using System.Collections.Concurrent;
using System.Net.Sockets;
using System.Reflection;
using System.Text;
using GitHub.DistributedTask.Pipelines;
using GitHub.DistributedTask.WebApi;
using GitHub.Runner.Common;
using GitHub.Runner.Worker;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;

internal static class RefusedJobProof
{
    const string RunsOnLine =
        "runs-on: ${{ github.event.pull_request.head.repo.fork && 'ubuntu-latest' || 'ciproxy' }}";
    const string Refusal = "ciproxy refused this job because its code comes from a fork.";

    // The JobRunner creates these services itself, so they record here.
    static readonly ConcurrentQueue<string> Trapped = new();

    static void Require(bool value, string label)
    {
        if (!value) throw new Exception("ASSERT: " + label);
    }

    internal static async Task RunAsync(AgentJobRequestMessage message, Socket listener, string jobId, string directory)
    {
        using var context = new HostContext("Worker", Path.Combine(directory, "refused.log"));
        var calls = new ConcurrentQueue<string>();
        var instances = Field<ConcurrentDictionary<Type, object>>(context, "_serviceInstances");
        var types = Field<ConcurrentDictionary<Type, Type>>(context, "_serviceTypes");
        instances[typeof(IConfigurationStore)] = Fake.Create<IConfigurationStore>(calls);
        instances[typeof(IJobServer)] = Fake.Create<IJobServer>(calls);
        instances[typeof(IJobServerQueue)] = Fake.Create<IJobServerQueue>(calls);
        types[typeof(IJobExtension)] = typeof(TrapExtension);
        types[typeof(IStepsRunner)] = typeof(TrapSteps);
        var runner = new JobRunner();
        runner.Initialize(context);
        var run = runner.RunAsync(message, CancellationToken.None);
        using (var socket = await listener.AcceptAsync())
        using (var stream = new NetworkStream(socket, ownsSocket: false))
        using (var reader = new StreamReader(stream, Encoding.UTF8, false, 4096, leaveOpen: true))
        {
            var original = JObject.Parse((await reader.ReadLineAsync())!);
            Require(original.Value<string>("job_id") == jobId, "the actual JobRunner sends the assignment");
            var reply = new JObject {
                ["handoff_protocol_version"] = 3, ["job_id"] = jobId,
                ["decision"] = "refused", ["reason"] = "fork"
            };
            await stream.WriteAsync(Encoding.UTF8.GetBytes(reply.ToString(Formatting.None) + "\n"));
        }
        var result = await run;
        var log = string.Join("\n", calls);
        Require(result == TaskResult.Failed, "a refused job completes as failed");
        Require(Trapped.IsEmpty, "a refused job prepares and runs no step: " + string.Join(", ", Trapped));
        Require(calls.Contains("completed Failed"), "GitHub receives the failed job result");
        Require(log.Contains("##[error]" + Refusal), "the job log gives the refusal");
        Require(log.Contains(RunsOnLine), "the job log gives the runs-on line");
        Require(calls.Any(x => x.StartsWith("issue Error " + Refusal) && x.Contains(RunsOnLine)),
            "the job record carries the refusal as an error");
        Console.WriteLine("PASS: refused fails the actual JobRunner with the refusal log and no step");
    }

    static T Field<T>(object owner, string name) =>
        (T)owner.GetType().GetField(name, BindingFlags.Instance | BindingFlags.NonPublic)!.GetValue(owner)!;

    public sealed class TrapExtension : IJobExtension
    {
        public void Initialize(IHostContext context) { }
        public Task<List<IStep>> InitializeJob(IExecutionContext jobContext, AgentJobRequestMessage message)
        {
            Trapped.Enqueue("job extension");
            return Task.FromResult(new List<IStep>());
        }
        public Task FinalizeJob(IExecutionContext jobContext, AgentJobRequestMessage message, DateTime jobStartTimeUtc)
        {
            Trapped.Enqueue("job finalization");
            return Task.CompletedTask;
        }
    }

    public sealed class TrapSteps : IStepsRunner
    {
        public void Initialize(IHostContext context) { }
        public Task RunAsync(IExecutionContext context)
        {
            Trapped.Enqueue("steps");
            return Task.CompletedTask;
        }
    }

    // Answers each call of a runner service with a neutral value, and records
    // log lines, issues, the job result, and any use of the job steps.
    public class Fake : DispatchProxy
    {
        ConcurrentQueue<string> _calls = new();

        internal static T Create<T>(ConcurrentQueue<string> calls)
        {
            var proxy = DispatchProxy.Create<T, Fake>()!;
            ((Fake)(object)proxy)._calls = calls;
            return proxy;
        }

        protected override object? Invoke(MethodInfo? method, object?[]? args)
        {
            switch (method!.Name)
            {
                case "GetSettings":
                    return new RunnerSettings { AgentName = "ciproxy-proof" };
                case "get_JobTelemetries":
                    return new List<JobTelemetry>();
                case "QueueWebConsoleLine":
                    _calls.Enqueue((string)args![1]!);
                    break;
                case "QueueTimelineRecordUpdate":
                    foreach (var issue in ((TimelineRecord)args![1]!).Issues)
                        _calls.Enqueue($"issue {issue.Type} {issue.Message}");
                    break;
                case "RaisePlanEventAsync":
                    if (args![3] is JobCompletedEvent completed)
                        _calls.Enqueue($"completed {completed.Result}");
                    break;
            }
            var type = method.ReturnType;
            if (type == typeof(void)) return null;
            if (type == typeof(Task)) return Task.CompletedTask;
            if (type.IsGenericType && type.GetGenericTypeDefinition() == typeof(Task<>))
            {
                var value = type.GenericTypeArguments[0];
                return typeof(Task).GetMethod(nameof(Task.FromResult))!.MakeGenericMethod(value)
                    .Invoke(null, new[] { value.IsValueType ? Activator.CreateInstance(value) : null });
            }
            return type.IsValueType ? Activator.CreateInstance(type) : null;
        }
    }
}
