using System.Text.Json;
using OpenOmsi.Launcher.Models;
using Serilog;
namespace OpenOmsi.Launcher.Services;
public interface INewsService { Task<ReleaseNote?> GetAsync(string? url); }
public interface IPreviewNewsService { ReleaseNote Get(); }
public sealed class PreviewNewsService : IPreviewNewsService
{
    public ReleaseNote Get() => new("0.2.0-preview.1", "Notas da versão preview", "Nova interface nativa e integração inicial com OMSI 2. Imagem ilustrativa.");
}
public sealed class NewsService(HttpClient http, ILogger log) : INewsService
{
    private static readonly JsonSerializerOptions Json = new(JsonSerializerDefaults.Web);
    public async Task<ReleaseNote?> GetAsync(string? url)
    {
        var cache = Path.Combine(AppPaths.DataDirectory, "news-cache.json");
        if (Uri.TryCreate(url, UriKind.Absolute, out var uri) && uri.Scheme == "https")
        {
            try
            {
                using var response = await http.GetAsync(uri, HttpCompletionOption.ResponseHeadersRead);
                response.EnsureSuccessStatusCode();
                if (response.Content.Headers.ContentLength is > 262144) throw new IOException("Feed muito grande.");
                using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(10));
                await using var stream = await response.Content.ReadAsStreamAsync(timeout.Token);
                using var buffer = new MemoryStream();
                var bytes = new byte[8192]; int count;
                while ((count = await stream.ReadAsync(bytes, timeout.Token)) > 0)
                {
                    if (buffer.Length + count > 262144) throw new IOException("Feed muito grande.");
                    buffer.Write(bytes, 0, count);
                }
                var note = JsonSerializer.Deserialize<ReleaseNote>(buffer.ToArray(), Json);
                if (note is null || string.IsNullOrWhiteSpace(note.Title) || note.Summary is null || note.Version is null) throw new JsonException("Feed inválido.");
                try
                {
                    Directory.CreateDirectory(AppPaths.DataDirectory);
                    await File.WriteAllTextAsync(cache + ".tmp", JsonSerializer.Serialize(note, Json));
                    File.Move(cache + ".tmp", cache, true);
                }
                catch (Exception ex) { log.Warning(ex, "News cache write failed"); }
                return note;
            }
            catch (Exception ex) { log.Warning(ex, "News unavailable; falling back to cache"); }
        }
        try { return File.Exists(cache) ? JsonSerializer.Deserialize<ReleaseNote>(await File.ReadAllTextAsync(cache), Json) : null; }
        catch (Exception ex) { log.Warning(ex, "News cache unavailable"); return null; }
    }
}