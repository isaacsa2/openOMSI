namespace OpenOmsi.Launcher.Services;

public static class AppPaths
{
    public static string DataDirectory => ForRoot(
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData));

    public static string ForRoot(string root) => Path.Combine(root, "OpenOmsi");
}