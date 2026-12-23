using System.Text.Json;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using RodTune.Core.Analysis;
using RodTune.Core.Formatting;
using RodTune.Core.Models;
using RodTune.Services.Fixes;
using RodTune.Services.Scanning;

namespace RodTune;

public partial class MainWindow : Window
{
    private readonly HardwareScanner _scanner = new();
    private readonly FixEngine _fixes = new();
    private ScanReport? _report;
    private readonly List<string> _sessionFixes = [];

    public MainWindow()
    {
        InitializeComponent();
        Loaded += async (_, _) => await ScanAsync();
    }

    private async void ScanClicked(object sender, RoutedEventArgs e) => await ScanAsync();

    private async Task ScanAsync()
    {
        ScanButton.IsEnabled = false;
        StatusText.Text = "Scanning hardware, Windows gaming settings, and caches...";
        try
        {
            _report = await Task.Run(() => _scanner.Scan());
            _report.AppliedFixes = [.. _sessionFixes];
            Render(_report);
            CopyButton.IsEnabled = true;
            StatusText.Text = $"Scan finished at {DateTime.Now:t}. Health {_report.HealthScore}/100 ({_report.HealthGrade}).";
        }
        catch (Exception ex)
        {
            StatusText.Text = "Scan failed: " + ex.Message;
        }
        finally
        {
            ScanButton.IsEnabled = true;
        }
    }

    private void Render(ScanReport report)
    {
        var hw = report.Hardware;
        ScoreText.Text = report.HealthScore.ToString();
        GradeText.Text = $"Grade {report.HealthGrade}";
        ScoreText.Foreground = report.HealthScore >= 80
            ? (Brush)FindResource("GoodBrush")
            : report.HealthScore >= 60
                ? (Brush)FindResource("WarnBrush")
                : (Brush)FindResource("DangerBrush");

        CpuText.Text = $"CPU: {hw.CpuName} ({hw.CpuCores} cores / {hw.CpuThreads} threads)";
        BoardText.Text = $"Board: {hw.Motherboard}. BIOS {hw.BiosVersion} ({hw.BiosDate})";
        RamText.Text = $"RAM: {hw.TotalRamGb:0.#} GB {hw.RamType} @ {hw.RamConfiguredMhz} MHz, {hw.RamStickCount} stick(s). {hw.RamLayout}";
        PowerText.Text = $"Power plan: {hw.PowerPlanName}";
        GpuText.Text = $"GPU: {hw.GpuName}, {hw.GpuVramGb:0.#} GB, driver {hw.GpuDriverVersion} ({hw.GpuDriverDate}). ReBAR: {hw.ResizableBarStatus}";
        DisplayText.Text = hw.Monitors.Count == 0
            ? "Display: none detected"
            : "Display: " + string.Join(" | ", hw.Monitors.Select(m => $"{m.Name} {m.CurrentHz}/{m.MaxHz} Hz"));
        DriveText.Text = "Drives: " + string.Join(" | ", hw.Drives.Select(d => $"{d.Letter} {d.FreePercent:0}% free"));
        CacheText.Text = $"Caches: NVIDIA {HardwareRules.FormatBytes(hw.Caches.NvidiaDxCacheBytes)}, AMD {HardwareRules.FormatBytes(hw.Caches.AmdDxCacheBytes)}, Temp {HardwareRules.FormatBytes(hw.Caches.UserTempBytes + hw.Caches.WindowsTempBytes)}";

        FindingsList.Items.Clear();
        foreach (var finding in report.Findings.OrderByDescending(f => f.Severity))
        {
            FindingsList.Items.Add(BuildFindingCard(finding));
        }

        StartupList.Items.Clear();
        var offenders = report.StartupApps.Where(a => a.IsOffender && !a.IsProtected).ToList();
        foreach (var app in offenders)
        {
            var box = new CheckBox
            {
                Content = $"{app.DisplayName} ({app.Location})",
                Tag = app,
                IsChecked = false
            };
            StartupList.Items.Add(box);
        }

        StartupFixButton.IsEnabled = offenders.Count > 0;
        if (offenders.Count == 0)
        {
            StartupList.Items.Add(new TextBlock { Style = (Style)FindResource("MutedText"), Text = "No common startup offenders detected." });
        }

        GuidesList.Items.Clear();
        foreach (var guide in report.Guides)
        {
            var card = new Border { Style = (Style)FindResource("CardBorder") };
            var stack = new StackPanel();
            stack.Children.Add(new TextBlock { Text = guide.Title, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0, 0, 0, 6) });
            stack.Children.Add(new TextBlock { Style = (Style)FindResource("MutedText"), Text = guide.Body });
            card.Child = stack;
            GuidesList.Items.Add(card);
        }
    }

    private Border BuildFindingCard(Finding finding)
    {
        var color = finding.Severity switch
        {
            FindingSeverity.ActionNeeded => (Brush)FindResource("DangerBrush"),
            FindingSeverity.Warning => (Brush)FindResource("WarnBrush"),
            FindingSeverity.Good => (Brush)FindResource("GoodBrush"),
            _ => (Brush)FindResource("AccentBlueBrush")
        };

        var label = finding.Severity switch
        {
            FindingSeverity.ActionNeeded => "Action Needed",
            FindingSeverity.Warning => "Warning",
            FindingSeverity.Good => "Good",
            _ => "Info"
        };

        var card = new Border { Style = (Style)FindResource("CardBorder") };
        var grid = new Grid();
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

        var stack = new StackPanel();
        stack.Children.Add(new TextBlock { Text = label, Foreground = color, FontWeight = FontWeights.SemiBold });
        stack.Children.Add(new TextBlock { Text = finding.Title, FontSize = 15, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0, 4, 0, 4) });
        stack.Children.Add(new TextBlock { Style = (Style)FindResource("MutedText"), Text = finding.Detail });
        grid.Children.Add(stack);

        if (finding.Fix != FixKind.None && finding.Fix != FixKind.DisableStartupApps)
        {
            var button = new Button
            {
                Style = (Style)FindResource("PrimaryButton"),
                Content = finding.RequiresAdmin ? "Fix (admin)" : "Fix",
                Tag = finding,
                VerticalAlignment = VerticalAlignment.Center,
                Margin = new Thickness(12, 0, 0, 0)
            };
            button.Click += FixClicked;
            Grid.SetColumn(button, 1);
            grid.Children.Add(button);
        }

        card.Child = grid;
        return card;
    }

    private async void FixClicked(object sender, RoutedEventArgs e)
    {
        if (sender is not Button { Tag: Finding finding } || _report is null)
        {
            return;
        }

        await ApplyFixAsync(finding.Fix, finding.RequiresAdmin, null);
    }

    private async void StartupFixClicked(object sender, RoutedEventArgs e)
    {
        if (_report is null)
        {
            return;
        }

        foreach (var item in StartupList.Items.OfType<CheckBox>())
        {
            if (item.Tag is StartupApp app)
            {
                app.Selected = item.IsChecked == true;
            }
        }

        var selected = _report.StartupApps.Where(a => a.Selected).ToList();
        var needsAdmin = selected.Any(s => s.Hive.Equals("HKLM", StringComparison.OrdinalIgnoreCase));
        await ApplyFixAsync(FixKind.DisableStartupApps, needsAdmin, selected);
    }

    private async Task ApplyFixAsync(FixKind kind, bool requiresAdmin, List<StartupApp>? startup)
    {
        if (_report is null)
        {
            return;
        }

        StatusText.Text = "Applying fix and writing a backup...";
        FixResult result;
        var restore = RestorePointCheck.IsChecked == true;

        if ((requiresAdmin || FixEngine.NeedsAdmin(kind) || restore) && !Elevation.IsAdministrator())
        {
            var args = $"--apply-fix {kind}";
            if (startup is { Count: > 0 })
            {
                args += " --startup \"" + string.Join(",", startup.Where(s => s.Selected).Select(s => s.Id)) + "\"";
            }

            if (restore)
            {
                args += " --restore-point";
            }

            var code = await Task.Run(() => Elevation.RunElevated(args));
            result = ReadCliResult(code);
        }
        else
        {
            result = await Task.Run(() => _fixes.Apply(kind, _report, startup, restore));
        }

        StatusText.Text = result.Message;
        if (result.Success)
        {
            _sessionFixes.Add(result.Message);
            if (result.RequiresReboot)
            {
                MessageBox.Show(this, result.Message, "RodTune", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }
        else
        {
            MessageBox.Show(this, result.Message, "RodTune", MessageBoxButton.OK, MessageBoxImage.Warning);
        }

        await ScanAsync();
    }

    private async void UndoClicked(object sender, RoutedEventArgs e)
    {
        StatusText.Text = "Restoring the latest RodTune backup...";
        FixResult result;
        if (!Elevation.IsAdministrator())
        {
            var code = await Task.Run(() => Elevation.RunElevated("--undo"));
            result = code == 1223
                ? _fixes.UndoLatest()
                : ReadCliResult(code);
        }
        else
        {
            result = await Task.Run(() => _fixes.UndoLatest());
        }

        StatusText.Text = result.Message;
        if (!result.Success)
        {
            MessageBox.Show(this, result.Message, "RodTune", MessageBoxButton.OK, MessageBoxImage.Information);
        }

        await ScanAsync();
    }

    private void CopyClicked(object sender, RoutedEventArgs e)
    {
        if (_report is null)
        {
            return;
        }

        _report.AppliedFixes = [.. _sessionFixes];
        var markdown = DiscordFormatter.Format(_report);
        Clipboard.SetText(markdown);
        StatusText.Text = "Copied a Discord-ready summary. Usernames, IPs, serials, and personal paths are stripped.";
    }

    private static FixResult ReadCliResult(int code)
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
                return JsonSerializer.Deserialize<FixResult>(File.ReadAllText(path))
                       ?? new FixResult { Success = code == 0, Message = code == 0 ? "Fix applied." : "Fix failed." };
            }
            catch
            {
                // Fall through to the exit code.
            }
        }

        return new FixResult
        {
            Success = code == 0,
            Message = code == 0 ? "Fix applied." : "The elevated helper did not finish successfully."
        };
    }
}
