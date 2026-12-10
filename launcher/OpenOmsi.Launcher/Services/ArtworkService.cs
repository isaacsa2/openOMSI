using Avalonia.Media.Imaging;
using Avalonia.Platform;
using Serilog;
namespace OpenOmsi.Launcher.Services;
public sealed class ArtworkService(ILogger log)
{
    public Bitmap? Load(string name, string? fallback = null)
    {
        // Portable overrides, then embedded resource. PNGs supplied in preview asset pack.
        foreach (var path in new[] { Path.Combine(AppContext.BaseDirectory, "Assets", "Backgrounds", name),
            Path.Combine(AppPaths.DataDirectory, "Assets", "Backgrounds", name) })
        {
            try { if (File.Exists(path)) return new Bitmap(path); }
            catch (Exception ex) { log.Warning(ex, "Invalid artwork {Path}", path); }
        }
        foreach (var candidate in new[] { name, fallback }.OfType<string>())
        {
            try
            {
                var uri = new Uri("avares://OpenOmsi.Launcher/Assets/Backgrounds/" + candidate);
                if (AssetLoader.Exists(uri)) { using var stream = AssetLoader.Open(uri); return new Bitmap(stream); }
            }
            catch (Exception ex) { log.Warning(ex, "Could not load artwork {Name}", candidate); }
        }
        return null;
    }
}