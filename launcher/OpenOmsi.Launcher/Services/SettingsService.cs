using System.Text.Json;
using OpenOmsi.Launcher.Models;
using Serilog;
namespace OpenOmsi.Launcher.Services;
public interface ISettingsService
{
    Task<LauncherSettings> LoadAsync();
    Task SaveAsync(LauncherSettings settings);
}
public sealed class SettingsService(ILogger log) : ISettingsService
{
    public async Task<LauncherSettings> LoadAsync()
    {
        var path = Path.Combine(AppPaths.DataDirectory, "settings.json");
        try
        {
            return File.Exists(path) ? JsonSerializer.Deserialize<LauncherSettings>(await File.ReadAllTextAsync(path)) ?? new() : new();
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or JsonException)
        { log.Warning(ex, "Settings could not be read"); return new(); }
    }
    public async Task SaveAsync(LauncherSettings settings)
    {
        Directory.CreateDirectory(AppPaths.DataDirectory);
        var path = Path.Combine(AppPaths.DataDirectory, "settings.json");
        var temp = path + ".tmp";
        await File.WriteAllTextAsync(temp, JsonSerializer.Serialize(settings, new JsonSerializerOptions { WriteIndented = true }));
        File.Move(temp, path, true);
    }
}