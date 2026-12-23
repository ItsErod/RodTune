using RodTune.Core.Models;

namespace RodTune.Core.Safety;

public interface IStartupBackend
{
    IReadOnlyList<StartupApp> List();
    StartupSnapshot Capture();
    void SetEnabled(StartupApp entry, bool enabled);
    void SaveSnapshot(StartupSnapshot snapshot);
    void Restore(StartupSnapshot snapshot);
}

public sealed class StartupApplyResult
{
    public bool Success { get; set; }
    public string Message { get; set; } = "";
    public List<string> DisabledNames { get; set; } = [];
    public List<string> NeedsAdmin { get; set; } = [];
}

public static class StartupManager
{
    public static void Classify(StartupApp app)
    {
        app.IsProtected = AntiCheatGuard.IsProtected($"{app.DisplayName} {app.Command} {app.ValueName} {app.Publisher}");
        app.Locked = app.IsProtected || StartupPolicy.IsLocked(app.DisplayName, app.Command, app.Publisher);
        app.DisplayName = StartupPolicy.FriendlyName(app.DisplayName, app.Command);
        app.IsOffender = !app.Locked && StartupCatalog.TryMatchOffender(app.DisplayName, app.Command, out _);
        app.KeepByDefault = app.Locked || StartupPolicy.KeepByDefault(app.DisplayName, app.Command, app.Publisher);
        if (string.IsNullOrWhiteSpace(app.Source))
        {
            app.Source = app.Location;
        }
    }

    public static List<string> DefaultKeepIds(IEnumerable<StartupApp> apps, IReadOnlyCollection<string>? remembered)
    {
        if (remembered is { Count: > 0 })
        {
            var locked = apps.Where(a => a.Locked).Select(a => a.Id);
            return remembered.Concat(locked).Distinct(StringComparer.OrdinalIgnoreCase).ToList();
        }

        return apps.Where(a => a.KeepByDefault || a.Locked).Select(a => a.Id).ToList();
    }

    public static StartupApplyResult Apply(IStartupBackend backend, IReadOnlyCollection<string> keepIds, bool isAdmin)
    {
        var apps = backend.List();
        foreach (var app in apps)
        {
            Classify(app);
        }

        var keep = keepIds.ToHashSet(StringComparer.OrdinalIgnoreCase);
        var toDisable = apps.Where(app => app.Enabled && !app.Locked && !keep.Contains(app.Id)).ToList();
        if (toDisable.Count == 0)
        {
            return new StartupApplyResult { Success = true, Message = "No startup apps needed to be disabled." };
        }

        var adminItems = toDisable.Where(app => app.RequiresAdmin).Select(app => app.DisplayName).Distinct().ToList();
        if (adminItems.Count > 0 && !isAdmin)
        {
            return new StartupApplyResult
            {
                Success = false,
                NeedsAdmin = adminItems,
                Message = "These startup items need administrator rights: " + string.Join(", ", adminItems)
            };
        }

        backend.SaveSnapshot(backend.Capture());
        foreach (var app in toDisable)
        {
            backend.SetEnabled(app, false);
        }

        var names = toDisable.Select(app => app.DisplayName).Distinct().ToList();
        return new StartupApplyResult
        {
            Success = true,
            DisabledNames = names,
            Message = $"Disabled {names.Count} startup app(s): {string.Join(", ", names)}."
        };
    }

    public static StartupApplyResult SetEnabled(IStartupBackend backend, string id, bool enabled, bool isAdmin)
    {
        var app = backend.List().FirstOrDefault(item => item.Id.Equals(id, StringComparison.OrdinalIgnoreCase));
        if (app is null)
        {
            return new StartupApplyResult { Success = false, Message = "Startup app not found." };
        }

        Classify(app);
        if (app.Locked)
        {
            return new StartupApplyResult { Success = false, Message = $"{app.DisplayName} is locked and was left unchanged." };
        }

        if (app.RequiresAdmin && !isAdmin)
        {
            return new StartupApplyResult
            {
                Success = false,
                NeedsAdmin = [app.DisplayName],
                Message = $"{app.DisplayName} needs administrator rights."
            };
        }

        backend.SetEnabled(app, enabled);
        return new StartupApplyResult
        {
            Success = true,
            Message = enabled ? $"Enabled {app.DisplayName}." : $"Disabled {app.DisplayName}."
        };
    }
}
