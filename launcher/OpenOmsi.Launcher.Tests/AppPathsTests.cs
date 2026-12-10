using OpenOmsi.Launcher.Services;
using Xunit;

namespace OpenOmsi.Launcher.Tests;

public class AppPathsTests
{
    [Fact]
    public void DataDirectoryIsUnderProvidedRoot()
    {
        var root = Path.Combine(Path.GetTempPath(), "test-profile");
        Assert.Equal(Path.Combine(root, "OpenOmsi"), AppPaths.ForRoot(root));
    }
}