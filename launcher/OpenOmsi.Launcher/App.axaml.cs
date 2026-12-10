using Avalonia;
using Avalonia.Controls.ApplicationLifetimes;
using Avalonia.Markup.Xaml;
using Microsoft.Extensions.DependencyInjection;
using OpenOmsi.Launcher.ViewModels;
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
                .AddSingleton<MainWindowViewModel>()
                .AddTransient<MainWindow>()
                .BuildServiceProvider();
            desktop.MainWindow = services.GetRequiredService<MainWindow>();
            desktop.MainWindow.DataContext = services.GetRequiredService<MainWindowViewModel>();
            desktop.Exit += (_, _) => services.Dispose();
        }
        base.OnFrameworkInitializationCompleted();
    }
}