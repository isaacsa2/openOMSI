using CommunityToolkit.Mvvm.ComponentModel;

namespace OpenOmsi.Launcher.ViewModels;

public sealed partial class MainWindowViewModel : ObservableObject
{
    public string Title => "OpenOmsi Launcher · Preview";
}