using System.Net;
using System.Net.Sockets;
using System.Text;
using System.Text.Json;
using System.Text.Json.Serialization;
using RodTune.Core.Identity;
using RodTune.Core.Models;
using RodTune.Core.Safety;
using RodTune.Core.Security;
using RodTune.Services.Backup;
using RodTune.Services.Fixes;
using RodTune.Services.Identity;
using RodTune.Services.Scanning;
using RodTune.Services.Startup;

namespace RodTune.Helper;

internal sealed class LocalHttpServer : IDisposable
{
    private readonly HelperSession _session;
    private readonly TcpListener _listener;
    private readonly CancellationTokenSource _cts = new();
    private readonly HardwareScanner _scanner = new();
    private readonly FixEngine _fixes = new();
    private readonly BackupStore _backups = new();
    private readonly HistoryStore _history = new();
    private readonly StartupKeepStore _startupKeep = new();
    private readonly IStartupBackend _startupBackend = new WindowsStartupBackend();
    private readonly WindowsStartupBackend _startup = new();
    public IdleWatch Idle { get; } = new();
    private readonly JsonSerializerOptions _json = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
        Converters = { new JsonStringEnumConverter() }
    };

    public int Port { get; }
    public event Action? CleanupRequested;

    public LocalHttpServer(HelperSession session, int port)
    {
        _session = session;
        Port = port;
        _listener = new TcpListener(IPAddress.Loopback, port);
    }

    public void Start()
    {
        _listener.Start();
        _ = Task.Run(AcceptLoop);
    }

    public void Dispose()
    {
        _cts.Cancel();
        try { _listener.Stop(); } catch { /* shutting down */ }
        _cts.Dispose();
    }

    private async Task AcceptLoop()
    {
        while (!_cts.IsCancellationRequested)
        {
            try
            {
                var client = await _listener.AcceptTcpClientAsync(_cts.Token);
                _ = Task.Run(() => HandleClient(client));
            }
            catch (OperationCanceledException)
            {
                break;
            }
            catch
            {
                // Keep serving after a single bad accept.
            }
        }
    }

    private async Task HandleClient(TcpClient client)
    {
        using (client)
        using (var stream = client.GetStream())
        {
            HttpRequest? request = null;
            try
            {
                request = await ReadRequest(stream);
                if (request is null)
                {
                    return;
                }

                Idle.Touch(DateTime.UtcNow);
                var origin = request.Header("Origin");
                if (request.Method == "OPTIONS")
                {
                    await WriteResponse(stream, 204, "", origin, request);
                    return;
                }

                if (!string.IsNullOrEmpty(origin) && !OriginAllowlist.IsAllowed(origin))
                {
                    await WriteJson(stream, 403, new { error = "Origin is not allowed." }, origin, request);
                    return;
                }

                var path = request.Path;
                if (path == "/api/ping" && request.Method == "GET")
                {
                    var update = RodTune.Services.Update.HelperUpdater.LastStatus;
                    await WriteJson(stream, 200, new
                    {
                        ok = true,
                        port = Port,
                        name = "RodTune Helper",
                        version = update.CurrentVersion,
                        latestVersion = update.LatestVersion,
                        updateState = update.State,
                        updateMessage = update.Message
                    }, origin, request);
                    return;
                }

                if (path == "/api/pair" && request.Method == "POST")
                {
                    var body = JsonSerializer.Deserialize<PairRequest>(request.Body, _json);
                    if (body is null || !Pairing.FixedEquals(body.Code?.Trim().ToUpperInvariant(), _session.PairingCode))
                    {
                        await WriteJson(stream, 401, new { error = "Pairing code did not match." }, origin, request);
                        return;
                    }

                    await WriteJson(stream, 200, new { token = _session.Token, port = Port, historyKey = _history.GetOrCreateKey() }, origin, request);
                    return;
                }

                if (!IsAuthorized(request))
                {
                    await WriteJson(stream, 401, new { error = "Pairing token required." }, origin, request);
                    return;
                }

                if (path == "/api/scan" && request.Method is "GET" or "POST")
                {
                    Idle.BeginWork(DateTime.UtcNow);
                    try
                    {
                        var report = _scanner.Scan();
                        report.AppliedFixes = [.. _session.AppliedFixes];
                        await WriteJson(stream, 200, report, origin, request);
                    }
                    finally
                    {
                        Idle.EndWork(DateTime.UtcNow);
                    }

                    return;
                }

                if (path == "/api/update" && request.Method == "POST")
                {
                    var update = await RodTune.Services.Update.HelperUpdater.CheckAsync(true, () => Idle.IsBusy, Port, _session.Token, null);
                    await WriteJson(stream, 200, update, origin, request);
                    return;
                }

                if (path == "/api/identity" && request.Method == "GET")
                {
                    var detected = await NameDetector.DetectAsync(request.Query("discordClientId"));
                    await WriteJson(stream, 200, new
                    {
                        historyKey = _history.GetOrCreateKey(),
                        detectedName = detected.Name,
                        nameSource = detected.Source,
                        savedName = _history.LoadSavedName(),
                        discordUserId = NameDetector.LastDiscordUserId
                    }, origin, request);
                    return;
                }

                if (path == "/api/identity" && request.Method == "POST")
                {
                    var body = JsonSerializer.Deserialize<IdentityRequest>(request.Body, _json) ?? new IdentityRequest();
                    _history.SaveName(body.DisplayName);
                    await WriteJson(stream, 200, new { ok = true, savedName = _history.LoadSavedName() }, origin, request);
                    return;
                }

                if (path == "/api/reboot-firmware" && request.Method == "POST")
                {
                    var result = SystemActions.RestartIntoBios();
                    await WriteJson(stream, result.Success ? 200 : 400, result, origin, request);
                    return;
                }

                if (path == "/api/open" && request.Method == "POST")
                {
                    var body = JsonSerializer.Deserialize<OpenRequest>(request.Body, _json) ?? new OpenRequest();
                    var result = SystemActions.OpenTarget(body.Target ?? "");
                    await WriteJson(stream, result.Success ? 200 : 400, result, origin, request);
                    return;
                }

                if (path == "/api/crash-dumps" && request.Method == "GET")
                {
                    await WriteJson(stream, 200, SystemActions.ListCrashDumps(), origin, request);
                    return;
                }

                if (path == "/api/memory-diagnostic" && request.Method == "POST")
                {
                    await WriteJson(stream, 200, SystemActions.ScheduleMemoryDiagnostic(), origin, request);
                    return;
                }

                if (path == "/api/repair-windows" && request.Method == "POST")
                {
                    Idle.BeginWork(DateTime.UtcNow);
                    try
                    {
                        var result = SystemActions.RepairWindowsFiles();
                        await WriteJson(stream, result.Success ? 200 : 400, result, origin, request);
                    }
                    finally
                    {
                        Idle.EndWork(DateTime.UtcNow);
                    }

                    return;
                }

                if (path == "/api/driver-check" && request.Method == "GET")
                {
                    await WriteJson(stream, 200, SystemActions.CheckDriver(_scanner.Scan()), origin, request);
                    return;
                }

                if (path == "/api/overlays/close" && request.Method == "POST")
                {
                    Idle.BeginWork(DateTime.UtcNow);
                    try
                    {
                        var body = JsonSerializer.Deserialize<OverlayCloseRequest>(request.Body, _json) ?? new OverlayCloseRequest();
                        var result = _fixes.CloseSelectedOverlays(body.ProcessNames ?? []);
                        if (result.Success)
                        {
                            _session.AppliedFixes.Add(result.Message);
                        }

                        await WriteJson(stream, result.Success ? 200 : 400, result, origin, request);
                    }
                    finally
                    {
                        Idle.EndWork(DateTime.UtcNow);
                    }

                    return;
                }

                if (path == "/api/overlays/keep" && request.Method == "POST")
                {
                    var body = JsonSerializer.Deserialize<OverlayKeepRequest>(request.Body, _json) ?? new OverlayKeepRequest();
                    new RodTune.Core.Safety.OverlayKeepStore().Save(body.KeepNames ?? []);
                    await WriteJson(stream, 200, new { ok = true }, origin, request);
                    return;
                }

                if (path == "/api/startup/keep" && request.Method == "POST")
                {
                    var body = JsonSerializer.Deserialize<StartupKeepRequest>(request.Body, _json) ?? new StartupKeepRequest();
                    _startupKeep.SaveKeepIds(_history.GetOrCreateKey(), body.KeepIds ?? []);
                    await WriteJson(stream, 200, new { ok = true }, origin, request);
                    return;
                }

                if (path == "/api/startup/apply" && request.Method == "POST")
                {
                    Idle.BeginWork(DateTime.UtcNow);
                    try
                    {
                        var body = JsonSerializer.Deserialize<StartupKeepRequest>(request.Body, _json) ?? new StartupKeepRequest();
                        var keepIds = body.KeepIds ?? [];
                        _startupKeep.SaveKeepIds(_history.GetOrCreateKey(), keepIds);
                        var result = ApplyStartup(keepIds);
                        if (result.Success)
                        {
                            _session.AppliedFixes.Add(result.Message);
                        }

                        await WriteJson(stream, result.Success ? 200 : 400, result, origin, request);
                    }
                    finally
                    {
                        Idle.EndWork(DateTime.UtcNow);
                    }

                    return;
                }

                if (path == "/api/startup/toggle" && request.Method == "POST")
                {
                    Idle.BeginWork(DateTime.UtcNow);
                    try
                    {
                        var body = JsonSerializer.Deserialize<StartupToggleRequest>(request.Body, _json) ?? new StartupToggleRequest();
                        var result = ToggleStartup(body.Id ?? "", body.Enabled);
                        await WriteJson(stream, result.Success ? 200 : 400, result, origin, request);
                    }
                    finally
                    {
                        Idle.EndWork(DateTime.UtcNow);
                    }

                    return;
                }

                if (path == "/api/startup/undo" && request.Method == "POST")
                {
                    Idle.BeginWork(DateTime.UtcNow);
                    try
                    {
                        var snapshot = _startupKeep.LoadSnapshot();
                        if (snapshot is null)
                        {
                            await WriteJson(stream, 400, new { success = false, message = "No startup snapshot is saved." }, origin, request);
                            return;
                        }

                        if (snapshot.Entries.Any(entry => entry.Hive.Equals("HKLM", StringComparison.OrdinalIgnoreCase) || entry.Kind == "Task") && !Elevation.IsAdministrator())
                        {
                            var code = Elevation.RunElevated("--startup-undo");
                            await WriteJson(stream, 200, ReadElevatedResult(code), origin, request);
                            return;
                        }

                        _startup.Restore(snapshot);
                        await WriteJson(stream, 200, new { success = true, message = "Restored the startup snapshot from before the last Apply." }, origin, request);
                    }
                    finally
                    {
                        Idle.EndWork(DateTime.UtcNow);
                    }

                    return;
                }

                if (path == "/api/backups" && request.Method == "GET")
                {
                    var items = _backups.List().Select(b => new
                    {
                        b.Record.Id,
                        b.Record.FixId,
                        b.Record.Description,
                        b.Record.TimestampUtc,
                        b.Record.Irreversible,
                        b.Record.RequiresAdmin
                    });
                    await WriteJson(stream, 200, items, origin, request);
                    return;
                }

                if (path == "/api/fix" && request.Method == "POST")
                {
                    var body = JsonSerializer.Deserialize<FixRequest>(request.Body, _json) ?? new FixRequest();
                    var result = ApplyFix(body);
                    if (result.Success)
                    {
                        _session.AppliedFixes.Add(result.Message);
                    }

                    await WriteJson(stream, result.Success ? 200 : 400, result, origin, request);
                    return;
                }

                if (path == "/api/fix-all" && request.Method == "POST")
                {
                    var body = JsonSerializer.Deserialize<FixRequest>(request.Body, _json) ?? new FixRequest();
                    var results = ApplyAll(body.CreateRestorePoint);
                    await WriteJson(stream, 200, new { results, applied = _session.AppliedFixes }, origin, request);
                    return;
                }

                if (path == "/api/undo" && request.Method == "POST")
                {
                    var body = JsonSerializer.Deserialize<UndoRequest>(request.Body, _json) ?? new UndoRequest();
                    var result = Undo(body.BackupId);
                    await WriteJson(stream, result.Success ? 200 : 400, result, origin, request);
                    return;
                }

                if (path == "/api/cleanup" && request.Method == "POST")
                {
                    var body = JsonSerializer.Deserialize<CleanupRequest>(request.Body, _json) ?? new CleanupRequest();
                    _session.DeleteBackupsOnCleanup = body.DeleteBackups;
                    await WriteJson(stream, 200, new { ok = true, message = "Helper is shutting down." }, origin, request);
                    CleanupRequested?.Invoke();
                    return;
                }

                await WriteJson(stream, 404, new { error = "Not found." }, origin, request);
            }
            catch (Exception ex)
            {
                try
                {
                    // Keep the request Origin so the browser can read the error instead of reporting a CORS failure.
                    await WriteJson(stream, 500, new { error = "The helper hit an error: " + ex.Message }, request?.Header("Origin"), request);
                }
                catch
                {
                    // Client already gone.
                }
            }
        }
    }

    private FixResult ApplyFix(FixRequest body)
    {
        if (!Enum.TryParse<FixKind>(body.Fix, ignoreCase: true, out var kind))
        {
            return new FixResult { Success = false, Message = "Unknown fix." };
        }

        Idle.BeginWork(DateTime.UtcNow);
        try
        {
        var report = _scanner.Scan();
        List<StartupApp>? startup = null;
        if (kind == FixKind.DisableStartupApps)
        {
            var ids = (body.StartupIds ?? []).ToHashSet(StringComparer.OrdinalIgnoreCase);
            startup = report.StartupApps.Where(a => ids.Contains(a.Id)).ToList();
            foreach (var app in startup)
            {
                app.Selected = true;
            }
        }

        var needsAdmin = FixEngine.NeedsAdmin(kind) ||
                         (startup?.Any(s => s.Hive.Equals("HKLM", StringComparison.OrdinalIgnoreCase)) ?? false) ||
                         body.CreateRestorePoint;

        if (needsAdmin && !Elevation.IsAdministrator())
        {
            var args = $"--apply-fix {kind}";
            if (startup is { Count: > 0 })
            {
                args += " --startup \"" + string.Join(",", startup.Select(s => s.Id)) + "\"";
            }

            if (body.CreateRestorePoint)
            {
                args += " --restore-point";
            }

            var code = Elevation.RunElevated(args);
            return ReadElevatedResult(code);
        }

        return _fixes.Apply(kind, report, startup, body.CreateRestorePoint);
        }
        finally
        {
            Idle.EndWork(DateTime.UtcNow);
        }
    }

    private StartupApplyResult ApplyStartup(IReadOnlyCollection<string> keepIds)
    {
        var preview = StartupManager.Apply(new PreviewStartupBackend(_startup), keepIds, Elevation.IsAdministrator());
        if (!preview.Success && preview.NeedsAdmin.Count > 0 && !Elevation.IsAdministrator())
        {
            var code = Elevation.RunElevated("--startup-apply \"" + string.Join(",", keepIds) + "\"");
            var elevated = ReadElevatedResult(code);
            return new StartupApplyResult { Success = elevated.Success, Message = elevated.Message };
        }

        return StartupManager.Apply(_startup, keepIds, Elevation.IsAdministrator());
    }

    private StartupApplyResult ToggleStartup(string id, bool enabled)
    {
        // Every toggle keeps an undo point of the startup state before the change.
        try
        {
            if (_startup.List().Any(app => string.Equals(app.Id, id, StringComparison.OrdinalIgnoreCase) && !app.Locked))
            {
                _startupBackend.SaveSnapshot(_startupBackend.Capture());
            }
        }
        catch
        {
            // A missing backup never blocks the toggle itself.
        }

        var result = StartupManager.SetEnabled(_startup, id, enabled, Elevation.IsAdministrator());
        if (!result.Success && result.NeedsAdmin.Count > 0 && !Elevation.IsAdministrator())
        {
            var code = Elevation.RunElevated($"--startup-toggle \"{id}\" {(enabled ? "on" : "off")}");
            var elevated = ReadElevatedResult(code);
            if (!elevated.Success)
            {
                return new StartupApplyResult { Success = false, Message = elevated.Message };
            }
        }
        else if (!result.Success)
        {
            return result;
        }

        return StartupStateAfterChange(id, enabled);
    }

    /// <summary>Reports the real state Windows has after the toggle, so the switch on the page shows the truth.</summary>
    private StartupApplyResult StartupStateAfterChange(string id, bool wanted)
    {
        var apps = _startup.List().Where(app => string.Equals(app.Id, id, StringComparison.OrdinalIgnoreCase)).ToList();
        var app = apps.FirstOrDefault(a => a.Enabled == wanted) ?? apps.FirstOrDefault();
        if (app is null)
        {
            return new StartupApplyResult { Success = false, Message = "That startup app was not found any more." };
        }

        if (app.Enabled != wanted)
        {
            return new StartupApplyResult { Success = false, Message = $"{app.DisplayName} is still {(app.Enabled ? "on" : "off")} at startup. Windows did not keep the change." };
        }

        return new StartupApplyResult { Success = true, Message = $"{app.DisplayName} is now {(app.Enabled ? "on" : "off")} at startup." };
    }

    private List<FixResult> ApplyAll(bool createRestorePoint)
    {
        var report = _scanner.Scan();
        var kinds = report.Findings
            .Where(f => f.Fix is not FixKind.None and not FixKind.DisableStartupApps and not FixKind.StopBackgroundHogs)
            .Select(f => f.Fix)
            .Distinct()
            .ToList();

        var results = new List<FixResult>();
        var first = true;
        foreach (var kind in kinds)
        {
            var result = ApplyFix(new FixRequest
            {
                Fix = kind.ToString(),
                CreateRestorePoint = createRestorePoint && first
            });
            first = false;
            results.Add(result);
            if (result.Success)
            {
                _session.AppliedFixes.Add(result.Message);
            }
        }

        return results;
    }

    private FixResult Undo(string? backupId)
    {
        BackupRecord? record = null;
        if (!string.IsNullOrWhiteSpace(backupId))
        {
            record = _backups.List().Select(b => b.Record).FirstOrDefault(b => b.Id == backupId);
        }

        record ??= _backups.Latest();
        if (record is null)
        {
            return new FixResult { Success = false, Message = "No RodTune backup was found." };
        }

        if (record.RequiresAdmin && !Elevation.IsAdministrator())
        {
            var code = Elevation.RunElevated($"--undo {record.Id}");
            return ReadElevatedResult(code);
        }

        return _fixes.Restore(record);
    }

    private static FixResult ReadElevatedResult(int code)
    {
        if (code == 1223)
        {
            return new FixResult { Success = false, Message = "Administrator prompt was cancelled." };
        }

        var path = Path.Combine(Path.GetTempPath(), "RodTune", "last-fix-result.json");
        if (File.Exists(path))
        {
            try
            {
                return JsonSerializer.Deserialize<FixResult>(File.ReadAllText(path), new JsonSerializerOptions
                {
                    PropertyNameCaseInsensitive = true
                }) ?? new FixResult { Success = code == 0, Message = code == 0 ? "Fix applied." : "Fix failed." };
            }
            catch
            {
                // Fall through.
            }
        }

        return new FixResult
        {
            Success = code == 0,
            Message = code == 0 ? "Fix applied." : "The elevated helper did not finish successfully."
        };
    }

    private bool IsAuthorized(HttpRequest request)
    {
        var header = request.Header("X-RodTune-Token");
        var query = request.Query("token");
        return Pairing.FixedEquals(header, _session.Token) || Pairing.FixedEquals(query, _session.Token);
    }

    private async Task WriteJson(NetworkStream stream, int status, object payload, string? origin, HttpRequest? request)
    {
        var json = JsonSerializer.Serialize(payload, _json);
        await WriteResponse(stream, status, json, origin, request, "application/json; charset=utf-8");
    }

    private static async Task WriteResponse(NetworkStream stream, int status, string body, string? origin, HttpRequest? request, string contentType = "text/plain")
    {
        var bytes = Encoding.UTF8.GetBytes(body);
        var sb = new StringBuilder();
        sb.Append($"HTTP/1.1 {status} {Reason(status)}\r\n");
        sb.Append($"Content-Type: {contentType}\r\n");
        sb.Append($"Content-Length: {bytes.Length}\r\n");
        sb.Append("Connection: close\r\n");
        sb.Append("Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n");
        sb.Append("Access-Control-Allow-Headers: Content-Type, X-RodTune-Token, Authorization\r\n");
        sb.Append("Access-Control-Max-Age: 600\r\n");
        if (OriginAllowlist.IsAllowed(origin))
        {
            sb.Append($"Access-Control-Allow-Origin: {origin}\r\n");
            sb.Append("Vary: Origin\r\n");
        }

        if (string.Equals(request?.Header("Access-Control-Request-Private-Network"), "true", StringComparison.OrdinalIgnoreCase))
        {
            sb.Append("Access-Control-Allow-Private-Network: true\r\n");
        }

        sb.Append("\r\n");
        var header = Encoding.UTF8.GetBytes(sb.ToString());
        await stream.WriteAsync(header);
        if (bytes.Length > 0)
        {
            await stream.WriteAsync(bytes);
        }
    }

    private static string Reason(int status) => status switch
    {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        _ => "Error"
    };

    private static async Task<HttpRequest?> ReadRequest(NetworkStream stream)
    {
        var buffer = new MemoryStream();
        var chunk = new byte[4096];
        var headerEnd = -1;
        while (headerEnd < 0)
        {
            var read = await stream.ReadAsync(chunk);
            if (read <= 0)
            {
                return null;
            }

            buffer.Write(chunk, 0, read);
            var data = buffer.ToArray();
            headerEnd = IndexOf(data, "\r\n\r\n"u8.ToArray());
            if (buffer.Length > 1024 * 1024)
            {
                return null;
            }
        }

        var all = buffer.ToArray();
        var headerText = Encoding.UTF8.GetString(all, 0, headerEnd);
        var lines = headerText.Split("\r\n");
        var first = lines[0].Split(' ');
        if (first.Length < 2)
        {
            return null;
        }

        var headers = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        foreach (var line in lines.Skip(1))
        {
            var idx = line.IndexOf(':');
            if (idx > 0)
            {
                headers[line[..idx].Trim()] = line[(idx + 1)..].Trim();
            }
        }

        var contentLength = 0;
        if (headers.TryGetValue("Content-Length", out var lenText))
        {
            int.TryParse(lenText, out contentLength);
        }

        var bodyStart = headerEnd + 4;
        var body = new MemoryStream();
        if (all.Length > bodyStart)
        {
            body.Write(all, bodyStart, all.Length - bodyStart);
        }

        while (body.Length < contentLength)
        {
            var read = await stream.ReadAsync(chunk);
            if (read <= 0)
            {
                break;
            }

            body.Write(chunk, 0, read);
        }

        var target = first[1];
        var path = target;
        var query = "";
        var q = target.IndexOf('?');
        if (q >= 0)
        {
            path = target[..q];
            query = target[(q + 1)..];
        }

        return new HttpRequest
        {
            Method = first[0].ToUpperInvariant(),
            Path = path,
            QueryString = query,
            Headers = headers,
            Body = Encoding.UTF8.GetString(body.ToArray())
        };
    }

    private static int IndexOf(byte[] haystack, byte[] needle)
    {
        for (var i = 0; i <= haystack.Length - needle.Length; i++)
        {
            var match = true;
            for (var j = 0; j < needle.Length; j++)
            {
                if (haystack[i + j] != needle[j])
                {
                    match = false;
                    break;
                }
            }

            if (match)
            {
                return i;
            }
        }

        return -1;
    }
}

internal sealed class HelperSession
{
    public string Token { get; init; } = "";
    public string PairingCode { get; init; } = "";
    public List<string> AppliedFixes { get; } = [];
    public bool DeleteBackupsOnCleanup { get; set; }
}

internal sealed class HttpRequest
{
    public string Method { get; set; } = "GET";
    public string Path { get; set; } = "/";
    public string QueryString { get; set; } = "";
    public Dictionary<string, string> Headers { get; set; } = new(StringComparer.OrdinalIgnoreCase);
    public string Body { get; set; } = "";

    public string? Header(string name) => Headers.TryGetValue(name, out var value) ? value : null;

    public string? Query(string name)
    {
        foreach (var part in QueryString.Split('&', StringSplitOptions.RemoveEmptyEntries))
        {
            var pair = part.Split('=', 2);
            if (pair.Length == 2 && pair[0].Equals(name, StringComparison.OrdinalIgnoreCase))
            {
                return Uri.UnescapeDataString(pair[1]);
            }
        }

        return null;
    }
}

internal sealed class PairRequest
{
    public string? Code { get; set; }
}

internal sealed class IdentityRequest
{
    public string? DisplayName { get; set; }
}

internal sealed class FixRequest
{
    public string Fix { get; set; } = "";
    public List<string>? StartupIds { get; set; }
    public bool CreateRestorePoint { get; set; }
}

internal sealed class UndoRequest
{
    public string? BackupId { get; set; }
}

internal sealed class CleanupRequest
{
    public bool DeleteBackups { get; set; }
}

internal sealed class OverlayKeepRequest
{
    public List<string>? KeepNames { get; set; }
}

internal sealed class StartupKeepRequest
{
    public List<string>? KeepIds { get; set; }
}

internal sealed class StartupToggleRequest
{
    public string? Id { get; set; }
    public bool Enabled { get; set; }
}

internal sealed class OverlayCloseRequest
{
    public List<string>? ProcessNames { get; set; }
}

internal sealed class OpenRequest
{
    public string? Target { get; set; }
}

internal sealed class PreviewStartupBackend : IStartupBackend
{
    private readonly IStartupBackend _inner;
    public PreviewStartupBackend(IStartupBackend inner) => _inner = inner;
    public IReadOnlyList<StartupApp> List() => _inner.List();
    public StartupSnapshot Capture() => _inner.Capture();
    public void SetEnabled(StartupApp entry, bool enabled) { }
    public void SaveSnapshot(StartupSnapshot snapshot) { }
    public void Restore(StartupSnapshot snapshot) { }
}
