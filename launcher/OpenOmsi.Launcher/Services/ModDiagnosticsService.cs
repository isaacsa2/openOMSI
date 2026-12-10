using OpenOmsi.Launcher.Models;
namespace OpenOmsi.Launcher.Services;
public interface IModDiagnosticsService { IReadOnlyList<ModIssue> GetIssues(string? gameDirectory); }
public sealed class PreviewModDiagnosticsService : IModDiagnosticsService
{
    // TODO: replace with actual read-only scan of installed mods and logfiles.
    public IReadOnlyList<ModIssue> GetIssues(string? gameDirectory) =>
    [
        new("Apache VIP 4 Midi Intercity", "Exemplo: textura ausente", IssueSeverity.Warning),
        new("Millennium III Trolebus", "Exemplo: conflito de scripts", IssueSeverity.Error)
    ];
}