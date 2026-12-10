using Avalonia;
using Serilog;
using OpenOmsi.Launcher.Services;

namespace OpenOmsi.Launcher;

internal static class Program
{
    [STAThread]
    public static int Main(string[] args)
    {
        Velopack.VelopackApp.Build().Run();
        try
        {
            Log.Logger = new LoggerConfiguration()
                .WriteTo.File(Path.Combine(AppPaths.DataDirectory, "logs", "launcher-.log"),
                    rollingInterval: RollingInterval.Day, retainedFileCountLimit: 7)
                .CreateLogger();
            Log.Information("Starting native launcher preview");
            return BuildAvaloniaApp().StartWithClassicDesktopLifetime(args);
        }
        catch (Exception ex)
        {
            Log.Fatal(ex, "Launcher startup failed");
            throw;
        }
        finally { Log.CloseAndFlush(); }
    }

    public static AppBuilder BuildAvaloniaApp() =>
        AppBuilder.Configure<App>().UsePlatformDetect().LogToTrace();
}