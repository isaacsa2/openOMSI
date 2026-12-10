using System.Text.RegularExpressions;
using Microsoft.Win32;
using Serilog;
namespace OpenOmsi.Launcher.Services;
public interface IGameDiscovery { string? Detect(); bool IsValid(string? directory); }
public sealed class SteamDiscovery(ILogger log) : IGameDiscovery
{
    // Optional discovery only. No account, entitlement or license checks.
    public const int AppId = 252530;
    public bool IsValid(string? directory)
    {
        try { return !string.IsNullOrWhiteSpace(directory) && File.Exists(Path.Combine(directory, "Omsi.exe")); }
        catch (Exception ex) when (ex is ArgumentException or IOException or UnauthorizedAccessException) { return false; }
    }
    public static IEnumerable<string> LibraryPaths(string vdf)
    {
        foreach (Match m in Regex.Matches(vdf, @"""path""\s*""((?:\\.|[^""\\])*)""", RegexOptions.IgnoreCase))
            yield return m.Groups[1].Value.Replace(@"\\", @"\");
        foreach (Match m in Regex.Matches(vdf, @"""\d+""\s*""((?:\\.|[^""\\])*)"""))
        {
            var value = m.Groups[1].Value.Replace(@"\\", @"\");
            if (value.Contains(':') || value.StartsWith('/')) yield return value;
        }
    }
    public static string? InstallDirectoryName(string manifest)
    {
        var m = Regex.Match(manifest, @"""installdir""\s*""([^""]+)""", RegexOptions.IgnoreCase);
        return m.Success && m.Groups[1].Value.IndexOfAny(new[] {'/', '\\', ':'}) < 0 && m.Groups[1].Value is not "." and not ".." ? m.Groups[1].Value : null;
    }
    public string? Detect()
    {
        if (!OperatingSystem.IsWindows()) return null;
        var roots = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        roots.Add(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86), "Steam"));
        try
        {
            using var user = Registry.CurrentUser.OpenSubKey(@"Software\Valve\Steam");
            using var machine = Registry.LocalMachine.OpenSubKey(@"SOFTWARE\WOW6432Node\Valve\Steam");
            foreach (var path in new[] { user?.GetValue("SteamPath") as string, machine?.GetValue("InstallPath") as string })
                if (!string.IsNullOrWhiteSpace(path)) roots.Add(path);
        }
        catch (Exception ex) { log.Warning(ex, "Steam registry lookup failed"); }
        foreach (var root in roots.ToArray())
        {
            try
            {
                var vdf = Path.Combine(root, "steamapps", "libraryfolders.vdf");
                if (File.Exists(vdf)) foreach (var library in LibraryPaths(File.ReadAllText(vdf))) roots.Add(library);
            }
            catch (Exception ex) { log.Warning(ex, "Could not read Steam library"); }
        }
        foreach (var root in roots)
        {
            try
            {
                var steamapps = Path.Combine(root, "steamapps");
                var manifest = Path.Combine(steamapps, $"appmanifest_{AppId}.acf");
                if (!File.Exists(manifest)) continue;
                var name = InstallDirectoryName(File.ReadAllText(manifest));
                if (name is null) continue;
                var path = Path.Combine(steamapps, "common", name);
                if (IsValid(path)) return path;
            }
            catch (Exception ex) { log.Warning(ex, "Could not inspect Steam manifest"); }
        }
        return null;
    }
}