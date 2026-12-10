using Velopack;
namespace OpenOmsi.Launcher.Services;
public interface IUpdateService { Task<string> CheckAsync(string? url); }
public sealed class UpdateService : IUpdateService
{
    public async Task<string> CheckAsync(string? url)
    {
        if (!Uri.TryCreate(url, UriKind.Absolute, out var uri) || uri.Scheme != "https")
            return "Feed de atualização ainda não configurado.";
        var manager = new UpdateManager(uri.AbsoluteUri);
        if (!manager.IsInstalled) return "Preview portátil: a atualização automática requer uma instalação Velopack.";
        var update = await manager.CheckForUpdatesAsync();
        if (update is null) return "Launcher atualizado.";
        // Preview policy: do not automatically download or apply an unapproved production release.
        return "Atualização disponível. A instalação automática será habilitada no canal aprovado.";
    }
}