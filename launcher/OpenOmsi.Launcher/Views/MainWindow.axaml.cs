using Avalonia.Controls;
using Avalonia.Input;
using Avalonia.Interactivity;

namespace OpenOmsi.Launcher.Views;

public partial class MainWindow : Window
{
    private WindowState beforeFullscreen = WindowState.Normal;
    public MainWindow() => InitializeComponent();

    protected override void OnKeyDown(KeyEventArgs e)
    {
        if (e.Key == Key.F11)
        {
            if (WindowState == WindowState.FullScreen) WindowState = beforeFullscreen;
            else { beforeFullscreen = WindowState == WindowState.Maximized ? WindowState.Maximized : WindowState.Normal; WindowState = WindowState.FullScreen; }
            e.Handled = true;
            return;
        }
        base.OnKeyDown(e);
    }

    private void OnTitlePointerPressed(object? sender, PointerPressedEventArgs e)
    {
        if (!e.GetCurrentPoint(this).Properties.IsLeftButtonPressed) return;
        if (e.ClickCount == 2) ToggleMaximize();
        else BeginMoveDrag(e);
    }

    private void OnMinimize(object? sender, RoutedEventArgs e) => WindowState = WindowState.Minimized;
    private void OnMaximize(object? sender, RoutedEventArgs e) => ToggleMaximize();
    private void OnClose(object? sender, RoutedEventArgs e) => Close();

    private void ToggleMaximize() =>
        WindowState = WindowState == WindowState.Maximized ? WindowState.Normal : WindowState.Maximized;
}