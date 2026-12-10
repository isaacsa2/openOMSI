using OpenOmsi.Launcher.Models;
using OpenOmsi.Launcher.Services;
using Serilog;
using Xunit;
namespace OpenOmsi.Launcher.Tests;
public class LauncherServicesTests
{
    [Fact] public void NavigationReturnsHome()
    { var nav = new NavigationService(); nav.Navigate(LauncherPage.Maps); Assert.Equal(LauncherPage.Maps, nav.Current); nav.Back(); Assert.Equal(LauncherPage.Home, nav.Current); }
    [Fact] public void LocalDirectoryNeedsNoSteamManifest()
    {
        var dir = Path.Combine(Path.GetTempPath(), Guid.NewGuid().ToString());
        Directory.CreateDirectory(dir);
        using var log = new LoggerConfiguration().CreateLogger();
        try { var discovery = new SteamDiscovery(log); Assert.False(discovery.IsValid(dir)); File.WriteAllText(Path.Combine(dir, "Omsi.exe"), "fixture"); Assert.True(discovery.IsValid(dir)); }
        finally { Directory.Delete(dir,true); }
    }
    [Fact] public void SteamManifestNameCannotEscapeLibrary()
    { Assert.Equal("OMSI 2", SteamDiscovery.InstallDirectoryName("\"installdir\" \"OMSI 2\"")); Assert.Null(SteamDiscovery.InstallDirectoryName("\"installdir\" \"../bad\"")); }
    [Fact] public void LaunchUsesGameWorkingDirectory()
    { var dir = Path.Combine(Path.GetTempPath(), "omsi"); var info = GameLauncher.CreateStartInfo(dir); Assert.Equal(dir, info.WorkingDirectory); Assert.Equal(Path.Combine(dir,"Omsi.exe"), info.FileName); }
    [Fact] public void LibraryParserHandlesModernAndLegacy()
    {
        Assert.Contains(@"D:\SteamLibrary", SteamDiscovery.LibraryPaths("\"path\" \"D:\\\\SteamLibrary\""));
        Assert.Contains(@"E:\Games", SteamDiscovery.LibraryPaths("\"1\" \"E:\\\\Games\""));
    }
}