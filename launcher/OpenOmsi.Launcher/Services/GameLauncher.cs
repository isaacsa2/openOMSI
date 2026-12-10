using System.Diagnostics;
namespace OpenOmsi.Launcher.Services;
public interface IGameLauncher { void Launch(string directory); }
public sealed class GameLauncher(IGameDiscovery discovery) : IGameLauncher
{
    public static ProcessStartInfo CreateStartInfo(string directory) => new()
    {
        FileName = Path.Combine(directory, "Omsi.exe"), WorkingDirectory = directory, UseShellExecute = false
    };
    public void Launch(string directory)
    {
        if (!OperatingSystem.IsWindows()) throw new PlatformNotSupportedException("OMSI 2 requer Windows.");
        if (!discovery.IsValid(directory)) throw new InvalidOperationException("A pasta não contém Omsi.exe.");
        using var process = Process.Start(CreateStartInfo(Path.GetFullPath(directory)));
        if (process is null) throw new InvalidOperationException("O jogo não pôde ser iniciado.");
    }
}