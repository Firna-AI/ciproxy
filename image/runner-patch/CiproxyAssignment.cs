// SPDX-License-Identifier: Apache-2.0
// Hold action setup until the host authorizes this original assignment,
// and fail a refused job before its first step.
using System;
using System.IO;
using System.Linq;
using System.Net.Sockets;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using GitHub.DistributedTask.Pipelines;
using GitHub.DistributedTask.WebApi;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;

namespace GitHub.Runner.Worker
{
    internal static class CiproxyAssignment
    {
        internal const int HandoffProtocolVersion = 3;

        // The log text of a refused job, from docs/protocol/job-routing.md.
        internal const string ForkRefusal =
            "ciproxy refused this job because its code comes from a fork. " +
            "A refused job fails before its first step. " +
            "To run fork jobs on a GitHub-hosted runner, use this runs-on line:";
        internal const string RunsOnLine =
            "runs-on: ${{ github.event.pull_request.head.repo.fork && 'ubuntu-latest' || 'ciproxy' }}";

        // Returns null when the steps can start, or the reason of a refusal.
        internal static async Task<string> PrepareAsync(AgentJobRequestMessage message, CancellationToken cancellationToken)
        {
            var path = Environment.GetEnvironmentVariable("CIPROXY_ASSIGNMENT_SOCKET");
            if (string.IsNullOrEmpty(path)) path = "/run/ciproxy/assignment.sock";
            var endpoint = message.Resources.Endpoints.Single(x =>
                string.Equals(x.Name, WellKnownServiceEndpointNames.SystemVssConnection,
                    StringComparison.OrdinalIgnoreCase));
            endpoint.Authorization.Parameters.TryGetValue("AccessToken", out var token);
            endpoint.Data.TryGetValue("CacheServerUrl", out var cacheUrl);
            endpoint.Data.TryGetValue("ResultsServiceUrl", out var resultsUrl);
            message.Variables.TryGetValue("actions_cache_mode", out VariableValue mode);
            var effectiveMode = mode?.Value;
            var jobId = message.JobId.ToString();
            var payload = new {
                handoff_protocol_version = HandoffProtocolVersion,
                job_id = jobId,
                runtime = new {
                    docker_data_bytes = 0,
                    proxy_url = "",
                    github_token = token ?? "",
                    cache_url = cacheUrl ?? "",
                    results_url = resultsUrl ?? "",
                    permissions = new {
                        read = effectiveMode == "read" || effectiveMode == "write",
                        write = effectiveMode == "write" || effectiveMode == "write-only"
                    }
                }
            };
            var bytes = Encoding.UTF8.GetBytes(JsonConvert.SerializeObject(payload) + "\n");
            while (true)
            {
                cancellationToken.ThrowIfCancellationRequested();
                try
                {
                    using var socket = new Socket(AddressFamily.Unix, SocketType.Stream, ProtocolType.Unspecified);
                    await socket.ConnectAsync(new UnixDomainSocketEndPoint(path), cancellationToken);
                    using var stream = new NetworkStream(socket, ownsSocket: false);
                    await stream.WriteAsync(bytes, cancellationToken);
                    using var reader = new StreamReader(stream, Encoding.UTF8, false, 4096, leaveOpen: true);
                    while (true)
                    {
                        var line = await reader.ReadLineAsync(cancellationToken);
                        if (line == null) throw new EndOfStreamException();
                        var reply = JObject.Parse(line);
                        if (reply["handoff_protocol_version"]?.Type != JTokenType.Integer ||
                            reply["handoff_protocol_version"]!.ToString() != HandoffProtocolVersion.ToString() ||
                            reply["job_id"]?.Type != JTokenType.String || reply.Value<string>("job_id") != jobId)
                            throw new InvalidDataException("Host decision does not match the assignment");
                        if (reply["preparing"]?.Type == JTokenType.Boolean && reply.Value<bool>("preparing"))
                        {
                            var acknowledged = new { handoff_protocol_version = HandoffProtocolVersion, job_id = jobId, acknowledged = true };
                            await stream.WriteAsync(Encoding.UTF8.GetBytes(JsonConvert.SerializeObject(acknowledged) + "\n"), cancellationToken);
                            continue;
                        }
                        var decision = reply["decision"]?.Type == JTokenType.String ? reply.Value<string>("decision") : null;
                        if (decision == "github_only") return null;
                        if (decision == "refused")
                        {
                            var reason = reply["reason"]?.Type == JTokenType.String ? reply.Value<string>("reason") : null;
                            return string.IsNullOrEmpty(reason) ? "unknown" : reason;
                        }
                        var proxy = reply["proxy_url"]?.Type == JTokenType.String ? reply.Value<string>("proxy_url") : null;
                        if (decision != "cache_ready" || string.IsNullOrEmpty(proxy))
                            throw new InvalidDataException("Host decision is unavailable");
                        endpoint.Data["CacheServerUrl"] = proxy;
                        endpoint.Data["ResultsServiceUrl"] = proxy;
                        return null;
                    }
                }
                catch (Exception error) when (error is IOException || error is SocketException || error is JsonException)
                {
                    // A transport error does not authorize action setup.
                }
                await Task.Delay(TimeSpan.FromSeconds(1), cancellationToken);
            }
        }

        // Write the refusal into the job log. The caller then completes the
        // job as failed, so no step runs.
        internal static void WriteRefusal(IExecutionContext jobContext, string reason)
        {
            if (reason == "fork")
            {
                jobContext.Error(ForkRefusal + " " + RunsOnLine);
                jobContext.Output(RunsOnLine);
                return;
            }
            jobContext.Error("ciproxy refused this job before its first step. Reason: " + reason + ".");
        }
    }
}
