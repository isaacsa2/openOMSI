using Avalonia.Media.Imaging;
using Avalonia.Platform;
using Serilog;
namespace OpenOmsi.Launcher.Services;
public sealed class ArtworkService(ILogger log)
{
    // Use original assets without resampling; packaged files are preferred over embedded fallback.
    public Bitmap? Load(params string[] names)
    {
        foreach (var directory in new[] {
            Path.Combine(AppContext.BaseDirectory, "Assets", "Backgrounds"),
            Path.Combine(AppPaths.DataDirectory, "Assets", "Backgrounds"),
            Path.Combine(AppContext.BaseDirectory, "Backgrounds")
        })
        foreach (var name in names)
        {
            var path = Path.Combine(directory, name);
            try
            {
                if (!File.Exists(path)) continue;
                var bitmap = new Bitmap(path);
                log.Information("Loaded artwork {Path} ({Width}x{Height})", path, bitmap.PixelSize.Width, bitmap.PixelSize.Height);
                return bitmap;
            }
            catch (Exception ex) { log.Warning(ex, "Invalid artwork {Path}", path); }
        }
        foreach (var name in names)
        {
            try
            {
                var uri = new Uri("avares://OpenOmsi.Launcher/Assets/Backgrounds/" + name);
                if (!AssetLoader.Exists(uri)) continue;
                using var stream = AssetLoader.Open(uri);
                var bitmap = new Bitmap(stream);
                log.Information("Loaded embedded artwork {Name} ({Width}x{Height})", name, bitmap.PixelSize.Width, bitmap.PixelSize.Height);
                return bitmap;
            }
            catch (Exception ex) { log.Warning(ex, "Could not load artwork {Name}", name); }
        }
        log.Warning("Artwork missing: {Names}", string.Join(", ", names));
        return null;
    }
}