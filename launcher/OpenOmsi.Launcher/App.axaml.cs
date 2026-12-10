using Avalonia;
using Avalonia.Controls.ApplicationLifetimes;
using Avalonia.Markup.Xaml;
using Microsoft.Extensions.DependencyInjection;
using OpenOmsi.Launcher.ViewModels;
using OpenOmsi.Launcher.Services;
using OpenOmsi.Launcher.Views;
using Serilog;

namespace OpenOmsi.Launcher;

public partial class App : Application
{
    public override void Initialize() => AvaloniaXamlLoader.Load(this);

    public override void OnFrameworkInitializationCompleted()
    {
        if (ApplicationLifetime is IClassicDesktopStyleApplicationLifetime desktop)
        {
            var services = new ServiceCollection()
                .AddSingleton<ILogger>(Log.Logger)
                .AddSingleton<INavigationService, NavigationService>()
                .AddSingleton<ISettingsService, SettingsService>()
                .AddSingleton<IGameDiscovery, SteamDiscovery>()
                .AddSingleton<IGameLauncher, GameLauncher>()
                .AddSingleton<INewsService, NewsService>()
                .AddSingleton<IPreviewNewsService, PreviewNewsService>()
                .AddSingleton<IModDiagnosticsService, PreviewModDiagnosticsService>()
                .AddSingleton<IUpdateService, UpdateService>()
                .AddSingleton<IDesktopService>(_ => new DesktopService(() => desktop.MainWindow))
                .AddSingleton(_ => new HttpClient { Timeout = TimeSpan.FromSeconds(10) })
                .AddSingleton<ArtworkService>()
                .AddSingleton<MainWindowViewModel>()
                .AddTransient<MainWindow>()
                .BuildServiceProvider();
            desktop.MainWindow = services.GetRequiredService<MainWindow>();
            var vm = services.GetRequiredService<MainWindowViewModel>();
            desktop.MainWindow.DataContext = vm;
            desktop.MainWindow.Opened += async (_, _) => await vm.InitializeAsync();
            desktop.Exit += (_, _) => services.Dispose();
        }
        base.OnFrameworkInitializationCompleted();
    }
}