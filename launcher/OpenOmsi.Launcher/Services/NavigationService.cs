using OpenOmsi.Launcher.Models;
namespace OpenOmsi.Launcher.Services;
public interface INavigationService
{
    LauncherPage Current { get; }
    event EventHandler? Changed;
    void Navigate(LauncherPage page);
    void Back();
}
public sealed class NavigationService : INavigationService
{
    public LauncherPage Current { get; private set; } = LauncherPage.Home;
    public event EventHandler? Changed;
    public void Navigate(LauncherPage page)
    {
        if (Current == page) return;
        Current = page;
        Changed?.Invoke(this, EventArgs.Empty);
    }
    public void Back() => Navigate(LauncherPage.Home);
}