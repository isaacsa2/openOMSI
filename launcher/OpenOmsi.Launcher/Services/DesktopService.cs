using Avalonia.Controls;
using Avalonia.Platform.Storage;
using System.Diagnostics;
namespace OpenOmsi.Launcher.Services;
public interface IDesktopService { Task<string?> PickFolderAsync(); void OpenLink(string url); void Exit(); }
public sealed class DesktopService(Func<Window?> getWindow) : IDesktopService
{
    public async Task<string?> PickFolderAsync()
    {
        var window = getWindow();
        if (window is null) return null;
        var folders = await window.StorageProvider.OpenFolderPickerAsync(new FolderPickerOpenOptions { Title = "Selecione a pasta do OMSI 2", AllowMultiple = false });
        return folders.FirstOrDefault()?.TryGetLocalPath();
    }
    public void OpenLink(string url)
    {
        if (!Uri.TryCreate(url, UriKind.Absolute, out var uri) || uri.Scheme != "https") throw new InvalidOperationException("Endereço inválido.");
        using var process = Process.Start(new ProcessStartInfo(uri.AbsoluteUri) { UseShellExecute = true });
    }
    public void Exit() => getWindow()?.Close();
}