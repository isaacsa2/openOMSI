namespace OpenOmsi.Launcher.Models;
public sealed record LauncherSettings(string? OmsiDirectory = null, string? NewsUrl = null, string? UpdateUrl = null, string? DiscordUrl = null);
public sealed record ReleaseNote(string Version, string Title, string Summary);
public enum IssueSeverity { Warning, Error }
public sealed record ModIssue(string Name, string Description, IssueSeverity Severity);
public enum LauncherPage { Home, Play, Maps, Buses, Mods, Community, Settings, Credits }